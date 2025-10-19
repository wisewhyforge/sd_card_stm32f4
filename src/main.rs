#![no_std]
#![no_main]

use core::cell::RefCell;
use core::fmt::Error;

use cortex_m_rt::entry;
use defmt::*;
use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_stm32::spi::{BitOrder, Spi};
use embassy_stm32::time::Hertz;
use heapless::arc_pool;
use heapless::pool::arc::{Arc, ArcPool};
use {defmt_rtt as _, panic_probe as _};
use embedded_sdmmc::{Directory, Mode, SdCard, TimeSource, Timestamp, Volume, VolumeIdx, VolumeManager};
use embassy_time::{Delay, Instant};
use embedded_hal_bus::spi::ExclusiveDevice;

const FILE_TO_CREATE: &str = "CREATE.TXT";


#[embassy_executor::main]
async fn main(_spawner: Spawner) -> ! {
    /// Code from https://github.com/rp-rs/rp-hal-boards/blob/main/boards/rp-pico/examples/pico_spi_sd_card.rs
    /// A dummy timesource, which is mostly important for creating files.
    #[derive(Default)]
    pub struct DummyTimesource();

    impl TimeSource for DummyTimesource {
        // In theory you could use the RTC of the rp2040 here, if you had
        // any external time synchronizing device.
        fn get_timestamp(&self) -> Timestamp {
            Timestamp {
                year_since_1970: 0,
                zero_indexed_month: 0,
                zero_indexed_day: 0,
                hours: 0,
                minutes: 0,
                seconds: 0,
            }
        }
    }
    defmt::info!("Hello World, dude!");

    let mut config = embassy_stm32::Config::default();
    // {
    //     use embassy_stm32::rcc::*;
    //     config.rcc.hse = Some(Hse {
    //         freq: Hertz(8_000_000),
    //         mode: HseMode::Oscillator,
    //     });
    //     config.rcc.pll_src = PllSource::HSE;
    //     config.rcc.pll = Some(Pll {
    //         prediv: PllPreDiv::DIV4,
    //         mul: PllMul::MUL168,
    //         divp: Some(PllPDiv::DIV2), // 8mhz / 4 * 168 / 2 = 168Mhz.
    //         divq: Some(PllQDiv::DIV7), // 8mhz / 4 * 168 / 7 = 48Mhz.
    //         divr: None,
    //     });
    //     config.rcc.ahb_pre = AHBPrescaler::DIV1;
    //     config.rcc.apb1_pre = APBPrescaler::DIV4;
    //     config.rcc.apb2_pre = APBPrescaler::DIV2;
    //     config.rcc.sys = Sysclk::PLL1_P;
    // }
    let p = embassy_stm32::init(config);


    let mut spi_config = embassy_stm32::spi::Config::default();
    spi_config.frequency = Hertz(10_000_000);
    spi_config.bit_order = BitOrder::MsbFirst;
    spi_config.gpio_speed = Speed::Low;

    let sck = p.PB13;
    let mosi = p.PB15;
    let miso = p.PB14;

    let mut spi = Spi::new_blocking(p.SPI2, sck, mosi, miso,  spi_config);



    // let mut buf: [u8; 1] = [0x55];
    // spi.blocking_transfer_in_place(&mut buf).unwrap();
    // info!("SPI loopback returned: {:x}", buf[0]);

    let mut buffer:[u8; 4] = [0xFF; 4];
    spi.blocking_transfer_in_place(&mut buffer).unwrap();
    defmt::info!("CMD8 response bytes: {=[u8]:x}", buffer);

    let spi_cs = Output::new(p.PA3, Level::High, Speed::Low);
    let spi_dev = ExclusiveDevice::new(spi, spi_cs, Delay).unwrap();
    let sd_card = SdCard::new(spi_dev, Delay);
    
   

    // sd_card.;


    info!("Init SD card controller and retrieve card size...");
    let sd_size = sd_card.num_bytes();
    // info!("SD Card Size: {}\n", sd_size);
    match(sd_size) {
        Ok(size) => {
            info!("SD Card Size: {}", size);
        },
        Err(e) => {
            info!("Error: {:?}", defmt::Debug2Format(&e));
        }
    }

    let mut volume_mgr = VolumeManager::new(sd_card, DummyTimesource::default());
    let volume = volume_mgr.open_volume(VolumeIdx(0)).unwrap();

    let root_dir = volume.open_root_dir().unwrap();
    info!("\nCreating file {}...", FILE_TO_CREATE);
    // This will panic if the file already exists: use ReadWriteCreateOrAppend
    // or ReadWriteCreateOrTruncate instead if you want to modify an existing
    // file.
    
    loop {
        
        if (!root_dir.find_directory_entry(FILE_TO_CREATE).is_err()) {
            info!("File with name {} already exists!", FILE_TO_CREATE);
            root_dir.delete_file_in_dir(FILE_TO_CREATE).unwrap();
            info!("Deleting File {}", FILE_TO_CREATE);

        }
        let f = root_dir.open_file_in_dir(FILE_TO_CREATE, Mode::ReadWriteCreate).unwrap();
        let mut i = 0;
        let mut start_timestamp: u32 = Instant::now().as_micros() as u32;
        // info!("Begin: {}",start_timestamp);
        f.write(&[0u8; 65536]).unwrap();
        
        let mut end_timestamp: u32 = Instant::now().as_micros() as u32;
        info!("Diff: {}", end_timestamp - start_timestamp);

        // start_timestamp = Instant::now().as_micros() as u32;
        // f.write(&[0u8; 8096]).unwrap();
        // end_timestamp = Instant::now().as_micros() as u32;


        // info!("End: {}", end_timestamp);
        // info!("Diff: {}", end_timestamp - start_timestamp);
        f.close().unwrap();

    }
}
