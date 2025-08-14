pub fn start_ai_protection() {
    // Включаем ANI, BCE, DOE
    spawn(async {
        loop {
            adjust_jitter().await;
            increase_padding_if_needed().await;
            run_decoy_traffic().await;
            tokio::time::sleep(Duration::from_secs(30)).await;
        }
    });
}