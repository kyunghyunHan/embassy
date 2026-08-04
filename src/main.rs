#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_time::Timer;
use esp_backtrace as _;
use esp_hal::gpio::{Level, Output, OutputConfig};
use esp_hal::timer::timg::TimerGroup;

esp_bootloader_esp_idf::esp_app_desc!();

#[embassy_executor::task]
async fn blink(mut led: Output<'static>) {
    loop {
        led.toggle();
        Timer::after_secs(3).await;
    }
}

#[embassy_executor::task]
async fn logger() {
    loop {
        esp_println::println!("Hello");
        Timer::after_secs(2).await;
    }
}

#[esp_hal_embassy::main]
async fn main(spawner: Spawner) {
    let peripherals = esp_hal::init(
        esp_hal::Config::default()
            .with_cpu_clock(esp_hal::clock::CpuClock::max()),
    );

    let timer_group = TimerGroup::new(peripherals.TIMG0);
    esp_hal_embassy::init(timer_group.timer0);

    let led = Output::new(peripherals.GPIO2, Level::Low, OutputConfig::default());

    spawner.spawn(blink(led)).unwrap();
    spawner.spawn(logger()).unwrap();
}
