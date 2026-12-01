//! USB peripheral driver for STM32 microcontrollers.
//!
//! This also serves as the reference implementation and example repository for the `usb-device`
//! crate for now.

#![no_std]

pub mod bus;
mod endpoint;
mod endpoint_memory;
mod registers;
pub use crate::bus::UsbBus;
pub use crate::endpoint_memory::MemoryAccess;

mod pac;

/// A trait for device-specific USB peripherals. Implement this to add support for a new hardware
/// platform. Peripherals that have this trait must have the same register block as STM32 USBFS
/// peripherals.
pub unsafe trait UsbPeripheral: Send + Sync {
    /// Pointer to the register block
    const REGISTERS: *const ();

    /// Embedded pull-up resistor on USB_DP line
    const DP_PULL_UP_FEATURE: bool;

    /// Pointer to the endpoint memory
    const EP_MEMORY: *const ();

    /// Endpoint memory size in bytes
    const EP_MEMORY_SIZE: usize;

    /// Endpoint memory access scheme
    ///
    /// See `MemoryAccess` enum for more details. Check Reference Manual to determine the correct access scheme to use.
    const EP_MEMORY_ACCESS: MemoryAccess;

    /// Enables USB device on its peripheral bus
    fn enable();

    /// Performs a chip specific startup delay
    ///
    /// This function is called in `UsbBus::enable()` after deasserting the `pdwn` bit and before
    /// peripheral initialization.
    fn startup_delay();

    /// Waits for received packet memory to become readable after CTR_RX is observed.
    ///
    /// Some peripherals assert CTR_RX before updating the buffer descriptor and
    /// packet memory. Implement the device's erratum workaround here; the OUT
    /// endpoint remains NAKed until the packet has been copied.
    fn wait_for_rx_memory() {}

    /// Reports whether endpoint 0 may accept an OUT packet now.
    ///
    /// The peripheral gives no handshake to a SETUP that arrives while an
    /// earlier endpoint 0 reception is unread, and a host sends the next SETUP
    /// microseconds after a control read's status OUT. Software that can be
    /// descheduled between an OUT arriving and reading it returns `false`
    /// while that can happen; endpoint 0 then NAKs OUT packets, which the host
    /// retries without limit.
    ///
    /// `poll` calls this on every call, so an implementation may track elapsed
    /// time here.
    fn ep0_out_ready(&self) -> bool {
        true
    }
}
