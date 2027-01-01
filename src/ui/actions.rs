//! Aksi tombol UI yang ditampung lalu diproses sistem gameplay.

use bevy::prelude::Resource;

/// Semua aksi tombol yang dikirim lewat observer `Activate`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiAction {
    // Menu utama & pengaturan
    GoSlotSelect,
    GoSettings,
    GoAbout,
    QuitApp,
    GoMainMenu,
    // Pilih slot & buat karakter
    SlotChosen(usize),
    BackToSlotSelect,
    CharKey(char),
    CharBackspace,
    CharClear,
    CharRandom,
    CharToggleLang,
    /// Pilih jalur karier: true = IT kantor, false = NOC (M6).
    CharSelectPath(bool),
    CharConfirm,
    // Pengaturan
    SettingsLang,
    SettingsGraphics,
    SettingsSensUp,
    SettingsSensDown,
    SettingsVolUp,
    SettingsVolDown,
    SettingsMuteToggle,
    SettingsAutoToggle,
    SettingsFpsToggle,
    SettingsBack,
    // Tutorial
    TutorialNext,
    TutorialSkip,
    // Briefing / jeda / rekap
    ShiftStart,
    ShiftPause,
    Resume,
    PauseSave,
    PauseLang,
    PauseGraphics,
    PauseTutorial,
    PauseMenu,
    NextDay,
    RecapMenu,
    BuyTool(usize),
    FiredRetry,
    FiredMenu,
    // HUD & overlay
    OpenMap,
    LiveRepairCustomer,
    LiveRepairTower,
    LivePowerAction,
    LiveOfficeAction,
    LiveSecurityAction,
    LiveOfficeFloor,
    OpenTerminal,
    CloseOverlay,
    Interact,
    // Form router
    FormFocusLan,
    FormFocusDns,
    FormKey(char),
    FormClear,
    FormBackspace,
    FormTest,
    FormApply,
    // Terminal cepat (M2)
    TerminalQuickPing,
    TerminalQuickTrace,
    TerminalQuickDns,
    TerminalQuickTraffic,
    TerminalQuickValidate,
    TerminalQuickLog,
    TerminalClear,
    // Edukasi M4: kurikulum, glosarium, sandbox, ujian, mini-game
    EduOpen,
    EduClose,
    EduBack,
    EduModule(u8),
    EduTaskDone(usize),
    EduQuizAnswer(usize),
    EduGlossary,
    EduGlossaryNext,
    EduSandbox,
    SandboxBreakDns,
    SandboxFixDns,
    SandboxToggleVlan,
    SandboxToggleLink,
    SandboxCheck,
    SandboxReset,
    EduExamStart,
    ExamChoose(usize),
    MinigameOpen(u8),
    MinigameStep(usize),
    MinigameReset,
    // Perusahaan M5: resign/lamar/wawancara/tawaran + anggaran Kepala
    CompanyOpen,
    CompanyClose,
    CompanyBack,
    CompanyResign,
    CompanyApply(usize),
    CompanyAnswer(usize),
    CompanyAccept,
    CompanyReject,
    CompanyBudget,
    BudgetBuy(usize),
    // Aplikasi manajemen perangkat per merek
    DeviceClose,
    DeviceApp(usize),
    DeviceMenu(usize),
    DeviceField(usize),
    DeviceKey(char),
    DeviceBackspace,
    DeviceClear,
    DeviceApply,
    DeviceTerminalRun,
    DeviceScroll(i32),
    DeviceSafeMode,
    /// Buka/tutup flyout submenu sidebar (0=IP, 1=System).
    DeviceFlyout(usize),
    /// Geser jendela anak MakroBox (dx, dy piksel).
    DeviceWindowMove(i32, i32),
    /// Jendela anak MakroBox ke depan/belakang tumpukan.
    DeviceWindowFront,
    // Browser Krom di monitor (halaman lokal offline)
    BrowserOpen,
    BrowserTab(usize),
    BrowserTabClose(usize),
    BrowserClose,
    BrowserBack,
    BrowserForward,
    BrowserReload,
    BrowserHome,
    BrowserMenu,
    BrowserStar,
    BrowserOmnibox,
    BrowserKey(char),
    BrowserBackspace,
    BrowserGo,
    BrowserBookmark(usize),
    /// Chip taskbar monitor: pindah/minimize aplikasi berjalan.
    TaskbarApp(usize),
    /// Tutup aplikasi dari chip taskbar monitor.
    TaskbarClose(usize),
    // Store + atur ruangan dari monitor
    MonitorStartToggle,
    StoreOpen,
    BuyRack(usize),
    ArrangeOpen,
    ArrangeSelect(usize),
    ArrangeCancel,
    ArrangeCell(usize),
    ArrangeRotate,
}

/// Antrean aksi UI; tiap sistem handler mengambil aksi yang dia tangani saja.
#[derive(Resource, Debug, Default)]
pub struct PendingAction {
    queue: Vec<UiAction>,
}

impl PendingAction {
    pub fn push(&mut self, action: UiAction) {
        self.queue.push(action);
    }

    /// Ambil semua aksi yang lolos predikat; sisanya tetap di antrean.
    pub fn take_where(&mut self, mut predicate: impl FnMut(&UiAction) -> bool) -> Vec<UiAction> {
        let mut taken = Vec::new();
        let mut kept = Vec::new();
        for action in self.queue.drain(..) {
            if predicate(&action) {
                taken.push(action);
            } else {
                kept.push(action);
            }
        }
        self.queue = kept;
        taken
    }

    /// Lihat antrean tanpa mengambil (mis. pemicu animasi tangan).
    pub fn peek_any(&self, predicate: impl FnMut(&UiAction) -> bool) -> bool {
        self.queue.iter().any(predicate)
    }

    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }
}
