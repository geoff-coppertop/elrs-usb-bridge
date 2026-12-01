//! ELRS receiver → USB HID joystick bridge for the RP2350.
//!
//! Reads CRSF frames from a RadioMaster RP2 (or any ELRS receiver) on UART0
//! and presents the channels as a generic USB gamepad.
//!
//! Wiring: receiver TX → GPIO1 (UART0 RX), receiver RX → GPIO0 (UART0 TX),
//! 5 V and GND from the board. See docs/hardware.md.

#![no_std]
#![no_main]
#![feature(impl_trait_in_assoc_type)]

use defmt::{info, warn};
use embassy_executor::Spawner;
use embassy_futures::select::{Either, select};
use embassy_rp::bind_interrupts;
use embassy_rp::gpio::{Input, Level, Output, Pull};
use embassy_rp::peripherals::{UART0, USB};
use embassy_rp::uart::{BufferedInterruptHandler, BufferedUart, Config as UartConfig};
use embassy_rp::usb::{Driver as UsbDriver, InterruptHandler as UsbIrq};
use embassy_time::{Duration, Instant, Timer};
use embassy_usb::class::hid::{
    Config as HidConfig, HidBootProtocol, HidSubclass, HidWriter, State as HidState,
};
use embassy_usb::{Builder as UsbBuilder, Config as UsbConfig, UsbDevice};
use embedded_io_async::Read;
use static_cell::StaticCell;
use {defmt_rtt as _, panic_probe as _};

use elrs_usb_bridge::crsf::{Frame, Parser};
use elrs_usb_bridge::hid::{REPORT_DESCRIPTOR, REPORT_LEN, serialize};
use elrs_usb_bridge::link::Watchdog;
use elrs_usb_bridge::mapping::Joystick;

bind_interrupts!(struct Irqs {
    USBCTRL_IRQ => UsbIrq<USB>;
    UART0_IRQ => BufferedInterruptHandler<UART0>;
});

/// CRSF is 420 000 baud, 8N1.
const CRSF_BAUD: u32 = 420_000;
/// No RC frame for this long means the radio link is lost.
const LINK_TIMEOUT_MS: u64 = 250;
/// Interval at which the neutral report is repeated while the link is down.
const FAILSAFE_REPORT_MS: u64 = 50;

type Usb = UsbDriver<'static, USB>;

#[embassy_executor::task]
async fn usb_task(mut device: UsbDevice<'static, Usb>) -> ! {
    device.run().await
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    info!("elrs-usb-bridge start");
    let p = embassy_rp::init(Default::default());
    let mut led = Output::new(p.PIN_25, Level::Low);

    // Receiver programming lines (see docs/hardware.md). PWR_ON is active low:
    // the receiver's P-MOSFET only conducts while GPIO3 is driven low, so this
    // must be held for the life of the program. BOOT stays hi-Z (an input with
    // no pull) until UART flashing is implemented; it must never be driven high.
    let _receiver_power = Output::new(p.PIN_3, Level::Low);
    let _receiver_boot = Input::new(p.PIN_2, Pull::None);

    // ── USB HID joystick ──────────────────────────────────────────────────────
    let driver = UsbDriver::new(p.USB, Irqs);

    // 0x1209:0x0001 is the pid.codes shared test VID/PID. Fine for a personal
    // device; get your own PID before distributing hardware.
    let mut config = UsbConfig::new(0x1209, 0x0001);
    config.manufacturer = Some("elrs-usb-bridge");
    config.product = Some("ELRS USB Joystick");
    config.serial_number = Some("0001");
    config.max_power = 100;
    config.max_packet_size_0 = 64;

    static CONFIG_DESC: StaticCell<[u8; 256]> = StaticCell::new();
    static BOS_DESC: StaticCell<[u8; 256]> = StaticCell::new();
    static CONTROL_BUF: StaticCell<[u8; 64]> = StaticCell::new();
    static HID_STATE: StaticCell<HidState> = StaticCell::new();

    let mut builder = UsbBuilder::new(
        driver,
        config,
        CONFIG_DESC.init([0; 256]),
        BOS_DESC.init([0; 256]),
        &mut [], // no Microsoft OS descriptors
        CONTROL_BUF.init([0; 64]),
    );

    let hid_config = HidConfig {
        report_descriptor: REPORT_DESCRIPTOR,
        request_handler: None,
        poll_ms: 1,
        max_packet_size: 64,
        hid_subclass: HidSubclass::No,
        hid_boot_protocol: HidBootProtocol::None,
    };
    let mut hid = HidWriter::<_, REPORT_LEN>::new(&mut builder, HID_STATE.init(HidState::new()), hid_config);
    spawner.spawn(usb_task(builder.build()).unwrap());

    // ── CRSF UART ─────────────────────────────────────────────────────────────
    let mut uart_config = UartConfig::default();
    uart_config.baudrate = CRSF_BAUD;

    static TX_BUF: StaticCell<[u8; 64]> = StaticCell::new();
    static RX_BUF: StaticCell<[u8; 256]> = StaticCell::new();
    let mut uart = BufferedUart::new(
        p.UART0,
        p.PIN_0, // TX (to receiver RX)
        p.PIN_1, // RX (from receiver TX)
        Irqs,
        TX_BUF.init([0; 64]),
        RX_BUF.init([0; 256]),
        uart_config,
    );

    // ── Bridge loop ───────────────────────────────────────────────────────────
    let mut parser = Parser::new();
    let mut watchdog = Watchdog::new(LINK_TIMEOUT_MS);
    let mut link_up = false;
    let mut buf = [0u8; 64];

    loop {
        let read = select(
            uart.read(&mut buf),
            Timer::after(Duration::from_millis(FAILSAFE_REPORT_MS)),
        )
        .await;

        let now = Instant::now().as_millis();
        let mut latest: Option<Joystick> = None;

        match read {
            Either::First(Ok(n)) => {
                for &byte in &buf[..n] {
                    if let Some(Frame::RcChannels(ch)) = parser.push(byte) {
                        watchdog.feed(now);
                        latest = Some(Joystick::from_channels(&ch));
                    }
                }
            }
            Either::First(Err(_)) => warn!("uart read error"),
            Either::Second(()) => {}
        }

        let alive = watchdog.is_alive(now);
        if alive != link_up {
            link_up = alive;
            info!("link {}", if alive { "up" } else { "lost" });
            led.set_level(if alive { Level::High } else { Level::Low });
        }

        // Send the newest sample once per read so a stalled host can't build
        // up a backlog of stale stick positions. While the link is down, keep
        // sending neutral so the sim doesn't hold the last input.
        let report = match (latest, alive) {
            (Some(js), true) => Some(js),
            (None, false) => Some(Joystick::neutral()),
            _ => None,
        };
        if let Some(js) = report {
            if hid.write(&serialize(&js)).await.is_err() {
                warn!("hid write failed");
            }
        }
    }
}
