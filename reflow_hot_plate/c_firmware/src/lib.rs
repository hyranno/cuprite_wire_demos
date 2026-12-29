//! The original firmware in C, unmodified (`original/firmware/`), on this computer: `build.rs` builds it with stand-ins
//! for the libraries of ST (`hal/`), and [`Firmware`] loads it and stands for the hardware.
//!
//! The state of the firmware is in its global variables, and nothing in it resets them. So each [`Firmware`] loads a copy of
//! the library, which has its own variables. Several can run at the same time.
//!
//! `main` runs too, though it never returns: `hal/host.c` gives it a stack of its own and leaves it where it waits for the
//! time, and [`Firmware::poll`] goes on there. A loop that waits for something else without reading the time would never
//! end here. The code itself takes no time, nor do the transfers. What goes to the display and to USB is not looked at.
//!
//! This is the code of the microcontroller, but not its processor: what C leaves undefined, such as a number that does not
//! fit, is what gcc makes of it for this computer.

use libloading::Library;
use std::{
    cell::{RefCell, RefMut},
    ffi::{c_int, c_void},
    fs, process,
    sync::atomic::{AtomicU32, Ordering},
};

/// The hardware, as far as the control uses it.
#[derive(Default)]
pub struct Hardware {
    /// `HAL_GetTick`: milliseconds since the start.
    pub now: u32,
    /// The compare value of TIM3, which is the duty cycle of the heater in steps of the timer.
    pub duty: u32,
    /// The 16 bits that the MAX6675 answers with in [`Firmware::step`].
    pub thermocouple: u16,
    /// The outputs of the ports A to D.
    ports: [u16; 4],
    /// Where the running transfer of the MAX6675 goes to.
    receiving: Option<*mut u16>,
    /// When TIM1 to TIM4 were started, if they run.
    timers: [Option<u32>; 4],
}

/// The C code calls back while a method of [`Firmware`] runs.
type Shared = RefCell<Hardware>;

/// `struct host` of `hal/stm32f1xx_hal.h`.
#[repr(C)]
struct Host {
    context: *const Shared,
    tick: extern "C" fn(&Shared) -> u32,
    write_pin: extern "C" fn(&Shared, u8, u16, c_int),
    read_pin: extern "C" fn(&Shared, u8, u16) -> c_int,
    timer: extern "C" fn(&Shared, u32, c_int),
    compare: extern "C" fn(&Shared, u32, u32, u32),
    spi_receive: extern "C" fn(&Shared, *mut u8, u16),
    i2c_write: extern "C" fn(&Shared, u16, u16, *const u8, u16),
    usb_send: extern "C" fn(&Shared, *const u8, u16),
    log: extern "C" fn(&Shared, u8),
    watchdog: extern "C" fn(&Shared),
}

extern "C" fn tick(hardware: &Shared) -> u32 {
    hardware.borrow().now
}

extern "C" fn write_pin(hardware: &Shared, port: u8, pin: u16, high: c_int) {
    let port = &mut hardware.borrow_mut().ports[usize::from(port - b'A')];
    *port = if high != 0 { *port | pin } else { *port & !pin };
}

extern "C" fn read_pin(hardware: &Shared, port: u8, pin: u16) -> c_int {
    (hardware.borrow().ports[usize::from(port - b'A')] & pin != 0).into()
}

extern "C" fn timer(hardware: &Shared, number: u32, running: c_int) {
    let mut hardware = hardware.borrow_mut();
    let now = hardware.now;
    hardware.timers[number as usize - 1] = (running != 0).then_some(now);
}

extern "C" fn compare(hardware: &Shared, _timer: u32, _channel: u32, value: u32) {
    hardware.borrow_mut().duty = value;
}

/// SPI1 has frames of 16 bits, and the firmware asks for one.
extern "C" fn spi_receive(hardware: &Shared, data: *mut u8, size: u16) {
    assert_eq!(size, 1);
    hardware.borrow_mut().receiving = Some(data.cast());
}

extern "C" fn i2c_write(_: &Shared, _address: u16, _memory: u16, _data: *const u8, _size: u16) {}
extern "C" fn usb_send(_: &Shared, _data: *const u8, _size: u16) {}
extern "C" fn log(_: &Shared, _character: u8) {}
extern "C" fn watchdog(_: &Shared) {}

/// `FSM_Device_State`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Welcome,
    Menu,
    Precheck,
    Heating,
    Done,
    Aborted,
    Error,
}

/// What `hfsm` has after the last run of the control loop. `hal/host.c` copies it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Control {
    pub state: State,
    /// In hundredths of a degree, as the next two.
    pub thermocouple: i32,
    pub rtd: i32,
    /// The higher one of the two.
    pub temperature: i32,
    /// In °C.
    pub target: i32,
}

/// The buttons, with their pins as in `main.h`.
#[derive(Debug, Clone, Copy)]
pub enum Button {
    Up = 1 << 13,
    Down = 1 << 14,
    Left = 1 << 8,
    Right = 1 << 9,
}

pub struct Firmware {
    library: Library,
    /// The library has its address.
    hardware: Box<Shared>,
}

impl Default for Firmware {
    fn default() -> Self {
        Self::new()
    }
}

impl Firmware {
    /// After a reset, up to where `main` waits for the first time: for the display, 120 ms before its loop.
    pub fn new() -> Self {
        // The same file would give the same library again, and with it the same variables.
        static COPIES: AtomicU32 = AtomicU32::new(0);
        let number = COPIES.fetch_add(1, Ordering::Relaxed);
        let name = format!("reflow_c_firmware_{}_{number}.so", process::id());
        let copy = std::env::temp_dir().join(name);
        fs::copy(env!("FIRMWARE"), &copy).unwrap();
        // SAFETY: the library is that of `build.rs`, and runs nothing when it is loaded.
        let library = unsafe { Library::new(&copy) };
        fs::remove_file(&copy).unwrap();

        let firmware = Firmware {
            library: library.unwrap(),
            hardware: Box::default(),
        };
        let host = Host {
            context: &raw const *firmware.hardware,
            tick,
            write_pin,
            read_pin,
            timer,
            compare,
            spi_receive,
            i2c_write,
            usb_send,
            log,
            watchdog,
        };
        // SAFETY: `host` has this type in `hal/stm32f1xx_hal.h`.
        unsafe { *firmware.variable("host") = host };
        firmware.run_main();
        firmware
    }

    fn variable<T>(&self, name: &str) -> *mut T {
        // SAFETY: only the address is taken here.
        *unsafe { self.library.get::<*mut T>(name) }.unwrap()
    }

    /// Runs `main` until it waits.
    fn run_main(&self) {
        // SAFETY: `void host_run(void)` of `hal/host.c`.
        unsafe { self.library.get::<extern "C" fn()>("host_run").unwrap()() }
    }

    /// Calls `void function(T *)` with the address of a global variable.
    ///
    /// # Safety
    /// The function must have this signature, and the variable the type `T`.
    unsafe fn call_with(&self, function: &str, variable: &str) {
        unsafe {
            let function = self
                .library
                .get::<extern "C" fn(*mut c_void)>(function)
                .unwrap();
            function(self.variable(variable));
        }
    }

    /// To look at the outputs, and to set the time and the inputs. Not to be kept while the firmware runs.
    pub fn hardware(&self) -> RefMut<'_, Hardware> {
        self.hardware.borrow_mut()
    }

    /// The code of the converter for the PT100, for all of the 100 samples that the DMA writes.
    pub fn set_adc(&self, code: u16) {
        // SAFETY: `volatile uint16_t RTD_ADC_REGISTER[RTD_SAMPLES]`, and the firmware does not run now.
        unsafe { *self.variable::<[u16; 100]>("RTD_ADC_REGISTER") = [code; 100] }
    }

    /// The interrupt of a button.
    pub fn press(&self, button: Button) {
        // SAFETY: `void HAL_GPIO_EXTI_Callback(uint16_t)`.
        unsafe {
            let callback = self
                .library
                .get::<extern "C" fn(u16)>("HAL_GPIO_EXTI_Callback")
                .unwrap();
            callback(button as u16);
        }
    }

    /// One millisecond, with the sensors as set.
    pub fn step(&self) {
        let now = self.hardware().now + 1;
        self.poll(now, || self.hardware().thermocouple);
    }

    /// Runs `main` at `now`, in milliseconds since the reset, until it waits, and then the interrupts that are due.
    /// `receive` is called if the firmware reads the MAX6675, and gives its 16 bits. The control loop runs only if `now` is
    /// a multiple of 100.
    pub fn poll(&self, now: u32, receive: impl FnOnce() -> u16) {
        self.hardware().now = now;

        self.run_main();

        let receiving = self.hardware().receiving.take();
        // SAFETY: the signatures are those of the C code. `data` is the variable that the firmware receives into.
        unsafe {
            if let Some(data) = receiving {
                data.write_volatile(receive());
                self.call_with("HAL_SPI_RxCpltCallback", "hspi1");
            }
            // TIM3 is the PWM, without an interrupt. The others have a period of 100 ms.
            for (index, handle) in [(3, "htim4"), (0, "htim1"), (1, "htim2")] {
                let started = self.hardware().timers[index];
                if started.is_some_and(|start| now > start && (now - start).is_multiple_of(100)) {
                    self.call_with("HAL_TIM_PeriodElapsedCallback", handle);
                }
            }
        }
    }

    pub fn run(&self, milliseconds: u32) {
        for _ in 0..milliseconds {
            self.step();
        }
    }

    /// Waits for the menu and starts `TS991AX35T4`, its fifth profile. Needs sensors without an error. The state is then
    /// [`State::Precheck`], and the first run of the control loop in it is 100 ms later.
    pub fn start(&self) {
        self.run(2200);
        for button in [Button::Down; 4] {
            self.press(button);
            self.run(100);
        }
        self.press(Button::Right);
    }

    pub fn control(&self) -> Control {
        let mut values = [0i32; 5];
        // SAFETY: `void host_control(int32_t out[5])` of `hal/host.c`.
        unsafe {
            let copy = self
                .library
                .get::<extern "C" fn(*mut i32)>("host_control")
                .unwrap();
            copy(values.as_mut_ptr());
        }
        let [state, thermocouple, rtd, temperature, target] = values;
        let state = match state {
            0 => State::Welcome,
            1 => State::Menu,
            2 => State::Precheck,
            3 => State::Heating,
            4 => State::Done,
            5 => State::Aborted,
            6 => State::Error,
            _ => unreachable!("state {state}"),
        };
        Control {
            state,
            thermocouple,
            rtd,
            temperature,
            target,
        }
    }
}
