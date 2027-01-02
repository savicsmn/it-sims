//! Ujian promosi tanpa panduan/mentor (PRD Bagian 9/12).
//!
//! Syarat: XP mencapai ambang jabatan berikutnya (5.000 / 16.000 /
//! 38.000) dan modul kurikulum jabatan saat ini tuntas (Junior modul
//! 1-2, Engineer 3-7, Senior 8-10). Ujian berisi 6 tantangan campuran
//! dari pool insiden jabatan berikutnya; pemain memilih tindakan yang
//! benar dari 3 pilihan tanpa petunjuk (`guidance` selalu false).
//! Lulus nilai >= 65 (minimal 4 dari 6 benar) menaikkan jabatan.
//! Gagal: jabatan tetap, reputasi -2 (lantai 1, ujian tidak pernah
//! langsung memecat), boleh ujian lagi setelah +600 XP.

use super::curriculum::promotion_curriculum_complete;
use crate::career::promotion::next_rank;
use crate::career::xp::next_promotion_xp;
use crate::incidents::definitions::{TaskAction, definitions};
use crate::save::model::SaveData;

/// Jumlah tantangan dalam satu ujian promosi (6 insiden campuran).
pub const EXAM_CHALLENGES: usize = 6;
/// Nilai minimal lulus ujian promosi (4 dari 6 benar = 66).
pub const EXAM_PASS_SCORE: u32 = 65;
/// Tambahan XP yang wajib dikumpulkan sebelum ujian ulang setelah gagal.
pub const EXAM_COOLDOWN_XP: u32 = 600;
/// Pengurangan reputasi bila gagal ujian.
pub const EXAM_FAIL_REPUTATION: i32 = 2;

/// Satu tantangan ujian: insiden jabatan berikutnya + 3 pilihan tindakan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExamChallenge {
    pub definition_id: String,
    /// Tindakan yang benar untuk insiden ini.
    pub action: TaskAction,
    pub choices: [TaskAction; 3],
    /// Indeks pilihan yang benar di `choices`.
    pub correct: usize,
}

/// Sesi ujian yang sedang berjalan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExamSession {
    pub from_rank: String,
    pub to_rank: String,
    pub challenges: Vec<ExamChallenge>,
    pub index: usize,
    pub correct_count: usize,
    pub mistakes: usize,
    /// Selalu false: ujian tanpa panduan/mentor.
    pub guidance: bool,
}

/// Alasan ujian belum boleh ditempuh.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExamError {
    NotEnoughXp,
    CurriculumIncomplete,
    Cooldown,
    TopRank,
}

/// Hasil akhir ujian setelah diterapkan ke save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExamOutcome {
    pub score: u32,
    pub passed: bool,
    pub new_rank: String,
}

/// Cek syarat ujian: jabatan belum tertinggi, cooldown selesai, XP cukup.
pub fn exam_eligible(data: &SaveData) -> Result<(), ExamError> {
    if next_rank(&data.rank).is_none() {
        return Err(ExamError::TopRank);
    }
    if data.xp < data.exam_cooldown_until_xp {
        return Err(ExamError::Cooldown);
    }
    let threshold = next_promotion_xp(&data.rank).ok_or(ExamError::TopRank)?;
    if data.xp < threshold {
        return Err(ExamError::NotEnoughXp);
    }
    if !promotion_curriculum_complete(data) {
        return Err(ExamError::CurriculumIncomplete);
    }
    Ok(())
}

/// RNG kecil deterministik (xorshift64*) agar ujian ter-seed bisa diulang
/// persis di tes dan tidak bisa di-farming dengan memuat ulang save.
fn next_rand(state: &mut u64) -> u64 {
    let mut x = if *state == 0 {
        0x9E37_79B9_7F4A_7C15
    } else {
        *state
    };
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    *state = x;
    x.wrapping_mul(0x2545_F491_4F6C_DD1D)
}

fn shuffle<T>(items: &mut [T], state: &mut u64) {
    for i in (1..items.len()).rev() {
        let j = (next_rand(state) % (i as u64 + 1)) as usize;
        items.swap(i, j);
    }
}

/// Mulai ujian: 6 tantangan dari pool insiden jabatan berikutnya
/// (bukan task rutin), pilihan tindakan diacak deterministik dari seed.
pub fn start_exam(data: &SaveData, seed: u64) -> Result<ExamSession, ExamError> {
    exam_eligible(data)?;
    let to_rank = next_rank(&data.rank).ok_or(ExamError::TopRank)?;
    let mut pool: Vec<_> = definitions()
        .iter()
        .filter(|d| d.min_rank == to_rank && !d.is_routine())
        .collect();
    let mut state = seed ^ 0xA076_1D64_78BD_642F;
    shuffle(&mut pool, &mut state);
    pool.truncate(EXAM_CHALLENGES);

    const ALL_ACTIONS: [TaskAction; 4] = [
        TaskAction::Dashboard,
        TaskAction::Terminal,
        TaskAction::Config,
        TaskAction::Interact,
    ];
    let challenges = pool
        .into_iter()
        .map(|def| {
            let mut wrong: Vec<TaskAction> = ALL_ACTIONS
                .iter()
                .copied()
                .filter(|a| *a != def.action)
                .collect();
            shuffle(&mut wrong, &mut state);
            let mut choices = [
                def.action,
                wrong.first().copied().unwrap_or(def.action),
                wrong.get(1).copied().unwrap_or(def.action),
            ];
            shuffle(&mut choices, &mut state);
            let correct = choices.iter().position(|a| *a == def.action).unwrap_or(0);
            ExamChallenge {
                definition_id: def.id.clone(),
                action: def.action,
                choices,
                correct,
            }
        })
        .collect();

    Ok(ExamSession {
        from_rank: data.rank.clone(),
        to_rank: to_rank.to_string(),
        challenges,
        index: 0,
        correct_count: 0,
        mistakes: 0,
        guidance: false,
    })
}

impl ExamSession {
    /// Tantangan aktif, `None` bila ujian sudah selesai dijawab.
    pub fn current(&self) -> Option<&ExamChallenge> {
        self.challenges.get(self.index)
    }

    /// Jawab tantangan aktif dengan indeks pilihan 0..=2.
    /// Mengembalikan true bila benar; jawaban di luar rentang atau
    /// setelah selesai dihitung salah/tidak mengubah sesi.
    pub fn answer(&mut self, choice: usize) -> bool {
        let Some(challenge) = self.current() else {
            return false;
        };
        let correct = choice == challenge.correct;
        if correct {
            self.correct_count += 1;
        } else {
            self.mistakes += 1;
        }
        self.index += 1;
        correct
    }

    pub fn is_done(&self) -> bool {
        self.index >= self.challenges.len()
    }

    /// Nilai 0..=100 dari jawaban benar sejauh ini.
    pub fn score(&self) -> u32 {
        if self.challenges.is_empty() {
            return 0;
        }
        (self.correct_count as u32 * 100 / self.challenges.len() as u32).min(100)
    }
}

/// Terapkan hasil ujian ke save (panggil sekali saat sesi selesai).
/// Lulus >= 65: jabatan naik dan cooldown dibersihkan. Gagal: reputasi
/// -2 dengan lantai 1 dan cooldown sampai XP saat ini + 600.
pub fn finish_exam(data: &mut SaveData, session: &ExamSession) -> ExamOutcome {
    let score = session.score();
    let passed = score >= EXAM_PASS_SCORE;
    data.exam_attempts = data.exam_attempts.saturating_add(1);
    if passed {
        data.rank = session.to_rank.clone();
        data.exam_cooldown_until_xp = 0;
    } else {
        data.reputation = (data.reputation - EXAM_FAIL_REPUTATION).max(1);
        data.exam_cooldown_until_xp = data.xp.saturating_add(EXAM_COOLDOWN_XP);
    }
    ExamOutcome {
        score,
        passed,
        new_rank: data.rank.clone(),
    }
}
