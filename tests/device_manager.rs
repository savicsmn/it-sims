//! Aplikasi manajemen perangkat per merek plesetan.

use it_sims::device_ui::model::{DeviceApp, DeviceManager};

#[test]
fn makrobox_menus_complete() {
    let menus = DeviceApp::MakroBox.menus();
    for expected in [
        "Interfaces",
        "Bridge",
        "IP > Addresses",
        "IP > DHCP Server",
        "IP > DHCP Client",
        "IP > DNS",
        "IP > Firewall",
        "IP > Routes",
        "Queues",
        "WiFi",
        "PPP",
        "System > Identity",
        "System > Resources",
        "Log",
        "New Terminal",
    ] {
        assert!(menus.contains(&expected), "MakroBox tanpa menu {expected}");
    }
    // Tiap aplikasi menunya khas aplikasi aslinya, bukan kerangka sama.
    for expected in [
        "Dashboard",
        "Statistics",
        "Map",
        "Devices",
        "Clients",
        "Insight",
    ] {
        assert!(DeviceApp::TepiOmada.menus().contains(&expected));
    }
    for expected in [
        "Monitor > Topology",
        "Monitor > NE List",
        "Monitor > Current Alarms",
        "Monitor > Performance",
        "Configuration > ONT List",
    ] {
        assert!(DeviceApp::WahweiOlt.menus().contains(&expected));
    }
    for expected in [
        "Topology",
        "Resource > NE List",
        "Fault > Current Alarm",
        "Configuration > PON/ONU",
    ] {
        assert!(DeviceApp::ZetiaOlt.menus().contains(&expected));
    }
    assert!(
        DeviceApp::FokusHisOlt
            .menus()
            .contains(&"ONU Configuration > ONU List")
    );
    assert!(
        DeviceApp::FokusHisOlt
            .menus()
            .contains(&"Profile > DBA Profile")
    );
    assert!(DeviceApp::EsGeKuOlt.menus().contains(&"ONU"));
    assert!(DeviceApp::EsGeKuOlt.menus().contains(&"DBA Profile"));
    // Menu antar aplikasi tidak identik.
    assert_ne!(DeviceApp::WahweiOlt.menus(), DeviceApp::ZetiaOlt.menus());
    assert_ne!(DeviceApp::FokusHisOlt.menus(), DeviceApp::EsGeKuOlt.menus());
}

#[test]
fn free_config_validated_by_simulation_not_template() {
    // IP bebas lain yang logis diterima.
    let mut manager = DeviceManager {
        lan_cidr: "192.168.50.1/24".to_string(),
        dhcp_pool: "192.168.50.100-192.168.50.200".to_string(),
        dns: "8.8.8.8".to_string(),
        vlan: "777".to_string(),
        ..Default::default()
    };
    assert!(manager.apply(), "{}", manager.message);
    // DHCP pool di luar subnet ditolak dengan penjelasan mentor.
    manager.dhcp_pool = "10.0.0.100-10.0.0.200".to_string();
    assert!(!manager.apply());
    assert!(manager.message.contains("DHCP pool"));
    // VLAN di luar rentang ditolak.
    manager.dhcp_pool = "192.168.50.100-192.168.50.200".to_string();
    manager.vlan = "5000".to_string();
    assert!(!manager.apply());
    assert!(manager.message.contains("VLAN"));
}

#[test]
fn makrobox_terminal_routeros_style() {
    let mut manager = DeviceManager::default();
    assert!(
        manager
            .run_terminal("/ip address print")
            .contains("bridge1")
    );
    assert!(
        manager
            .run_terminal("/ip dns print")
            .contains(&manager.dns.clone())
    );
    assert!(manager.run_terminal("/ping 8.8.8.8").contains("reply"));
    let out = manager.run_terminal("/ip dns set servers=1.1.1.1");
    assert!(out.contains("1.1.1.1"), "{out}");
    assert_eq!(manager.dns, "1.1.1.1");
    assert!(
        manager
            .run_terminal("/system identity set name=NOC-Baru")
            .contains("NOC-Baru")
    );
    assert!(manager.run_terminal("/perintah ngawur").contains("Mentor"));
}

#[test]
fn olt_rows_show_ont_redaman_profile() {
    let mut manager = DeviceManager::default();
    manager.open_app(DeviceApp::WahweiOlt);
    manager.menu = 6;
    assert!(manager.menu_rows().iter().any(|r| r.contains("F663")));
    manager.menu = 3;
    assert!(manager.menu_rows().iter().any(|r| r.contains("LOS")));
    manager.open_app(DeviceApp::TepiOmada);
    manager.menu = 8;
    assert!(manager.menu_rows().iter().any(|r| r.contains("SSID")));
}
