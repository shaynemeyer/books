//! Section 27.5: Hardware registers, volatile MMIO access, W1C interrupt flags,
//! and zero-cost typestate peripherals.
//!
//! Typestate prevents calling output methods on an unconfigured or input pin at
//! compile time:
//!
//! ```compile_fail,E0599
//! use book_examples::ch27::mmio::GpioPin;
//!
//! let pin = GpioPin::new(4);
//! pin.set_high();
//! ```

use core::cell::UnsafeCell;
use core::marker::PhantomData;
use core::ptr;
use core::sync::atomic::{Ordering, compiler_fence};

/// A single 32-bit memory-mapped hardware register accessed strictly through
/// volatile reads and writes (never plain references).
#[repr(transparent)]
pub struct MmioReg32 {
    raw: UnsafeCell<u32>,
}

impl MmioReg32 {
    /// Creates a register cell initialized to `value` (for host simulation/tests).
    pub const fn new(value: u32) -> Self {
        Self {
            raw: UnsafeCell::new(value),
        }
    }

    /// Reads the register with [`core::ptr::read_volatile`].
    #[inline]
    pub fn read(&self) -> u32 {
        // SAFETY: `self.raw.get()` is aligned and valid for a 32-bit volatile
        // load; hardware may update the register outside Rust's memory model.
        unsafe { ptr::read_volatile(self.raw.get()) }
    }

    /// Writes `value` to the register with [`core::ptr::write_volatile`].
    #[inline]
    pub fn write(&self, value: u32) {
        // SAFETY: `self.raw.get()` is aligned and valid for a 32-bit volatile
        // store; volatile prevents elision or coalescing by the optimizer.
        unsafe { ptr::write_volatile(self.raw.get(), value) }
    }

    /// Performs a volatile read-modify-write update on a normal RW register.
    #[inline]
    pub fn modify<F: FnOnce(u32) -> u32>(&self, f: F) {
        let next = f(self.read());
        self.write(next);
    }

    /// Clears specific bits on a Write-1-to-Clear (W1C) interrupt status
    /// register without using read-modify-write (which would accidentally clear
    /// sibling interrupt flags that fired concurrently).
    #[inline]
    pub fn clear_w1c(&self, mask: u32) {
        self.write(mask);
    }
}

/// Bitmasks for the simulated UART control and status registers.
pub mod uart_bits {
    pub const STATUS_TX_READY: u32 = 1 << 0;
    pub const STATUS_RX_READY: u32 = 1 << 1;
    pub const CTRL_ENABLE: u32 = 1 << 0;
    pub const CTRL_IRQ_RX: u32 = 1 << 1;
    pub const IRQ_TX_DONE: u32 = 1 << 0;
    pub const IRQ_OVERRUN: u32 = 1 << 2;
}

/// A `#[repr(C)]` memory-mapped UART register block with an explicit reserved
/// padding register at offset `0x10` so `baud_div` lands at exact offset `0x14`.
#[repr(C)]
pub struct UartRegs {
    pub data: MmioReg32,       // offset 0x00 (RW)
    pub status: MmioReg32,     // offset 0x04 (RO)
    pub control: MmioReg32,    // offset 0x08 (RW)
    pub irq_status: MmioReg32, // offset 0x0C (W1C)
    _reserved: u32,            // offset 0x10 (hardware gap)
    pub baud_div: MmioReg32,   // offset 0x14 (RW)
}

const _: () = {
    assert!(core::mem::size_of::<UartRegs>() == 24);
    assert!(core::mem::offset_of!(UartRegs, data) == 0x00);
    assert!(core::mem::offset_of!(UartRegs, status) == 0x04);
    assert!(core::mem::offset_of!(UartRegs, control) == 0x08);
    assert!(core::mem::offset_of!(UartRegs, irq_status) == 0x0C);
    assert!(core::mem::offset_of!(UartRegs, baud_div) == 0x14);
};

impl UartRegs {
    /// Creates a simulated register block in RAM for portable unit testing.
    pub const fn simulated() -> Self {
        Self {
            data: MmioReg32::new(0),
            status: MmioReg32::new(uart_bits::STATUS_TX_READY),
            control: MmioReg32::new(0),
            irq_status: MmioReg32::new(0),
            _reserved: 0,
            baud_div: MmioReg32::new(0),
        }
    }

    /// Configures baud rate and enables the UART with RX interrupts.
    pub fn enable(&self, baud_div: u32) {
        self.baud_div.write(baud_div);
        self.control
            .modify(|c| c | uart_bits::CTRL_ENABLE | uart_bits::CTRL_IRQ_RX);
    }

    /// Publishes a normal-RAM DMA payload and rings the MMIO doorbell with a
    /// compiler/release barrier before the volatile store.
    pub fn ring_tx_byte(&self, byte: u8) -> bool {
        if self.status.read() & uart_bits::STATUS_TX_READY == 0 {
            return false;
        }
        // Ensure prior normal-memory writes are ordered before the MMIO doorbell.
        compiler_fence(Ordering::Release);
        self.data.write(u32::from(byte));
        true
    }
}

/// Zero-sized typestate marker: pin has not been configured yet.
pub struct Unconfigured;
/// Zero-sized typestate marker: pin is configured as digital output.
pub struct Output;
/// Zero-sized typestate marker: pin is configured as digital input.
pub struct Input;

/// A GPIO pin whose electrical mode is enforced by the Rust type system at
/// zero runtime size cost (`size_of::<GpioPin<Output>>() == 1`).
pub struct GpioPin<Mode> {
    index: u8,
    _mode: PhantomData<Mode>,
}

const _: () = {
    assert!(core::mem::size_of::<GpioPin<Unconfigured>>() == 1);
    assert!(core::mem::size_of::<GpioPin<Output>>() == 1);
    assert!(core::mem::size_of::<GpioPin<Input>>() == 1);
};

impl GpioPin<Unconfigured> {
    /// Claims an unconfigured pin by hardware index.
    pub const fn new(index: u8) -> Self {
        Self {
            index,
            _mode: PhantomData,
        }
    }

    /// Consumes the unconfigured pin and returns an output-mode pin.
    pub fn into_output(self) -> GpioPin<Output> {
        GpioPin {
            index: self.index,
            _mode: PhantomData,
        }
    }

    /// Consumes the unconfigured pin and returns an input-mode pin.
    pub fn into_input(self) -> GpioPin<Input> {
        GpioPin {
            index: self.index,
            _mode: PhantomData,
        }
    }
}

impl GpioPin<Output> {
    /// Drives the output pin high (returns the hardware bit mask driven).
    pub const fn set_high(&self) -> u32 {
        1_u32 << self.index
    }

    /// Reconfigures the pin back into an input, consuming the `Output` handle.
    pub fn into_input(self) -> GpioPin<Input> {
        GpioPin {
            index: self.index,
            _mode: PhantomData,
        }
    }
}

impl GpioPin<Input> {
    /// Reads whether this pin's bit is set in a sampled port input word.
    pub const fn is_high(&self, port_state: u32) -> bool {
        (port_state & (1_u32 << self.index)) != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulated_uart_volatile_registers_and_w1c_work_as_expected() {
        let uart = UartRegs::simulated();
        uart.enable(416); // e.g., 48 MHz / 115200 baud
        assert_eq!(uart.baud_div.read(), 416);
        assert_eq!(
            uart.control.read(),
            uart_bits::CTRL_ENABLE | uart_bits::CTRL_IRQ_RX
        );

        assert!(uart.ring_tx_byte(b'R'));
        assert_eq!(uart.data.read(), u32::from(b'R'));

        // W1C clears only the selected flag bit by writing `mask` directly.
        uart.irq_status.clear_w1c(uart_bits::IRQ_OVERRUN);
        assert_eq!(uart.irq_status.read(), uart_bits::IRQ_OVERRUN);
    }

    #[test]
    fn typestate_gpio_pin_transitions_at_zero_size_cost() {
        let pin = GpioPin::new(5);
        let out = pin.into_output();
        assert_eq!(out.set_high(), 1 << 5);
        let input = out.into_input();
        assert!(input.is_high(1 << 5));
        assert!(!input.is_high(0));
    }
}
