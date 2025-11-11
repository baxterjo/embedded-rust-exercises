#![no_main]
#![no_std]

use dk::{
    peripheral::USBD,
    usbd::{self, Event},
};

use usb::{Descriptor, Request};

// this imports `src/lib.rs`to retrieve our global logger + panicking-behavior
use usb_app as _;

#[rtic::app(device = dk, peripherals = false)]
mod app {
    use super::*;

    #[local]
    struct MyLocalResources {
        usbd: USBD,
    }

    #[shared]
    struct MySharedResources {}

    #[init]
    fn init(_cx: init::Context) -> (MySharedResources, MyLocalResources) {
        let board = dk::init().unwrap();

        usbd::init(board.power, &board.usbd);

        (MySharedResources {}, MyLocalResources { usbd: board.usbd })
    }

    #[task(binds = USBD, local = [usbd])]
    fn handle_usb_interrupt(cx: handle_usb_interrupt::Context) {
        while let Some(event) = usbd::next_event(cx.local.usbd) {
            on_event(cx.local.usbd, event)
        }
    }
}

/// Handle a USB event (in interrupt context)
fn on_event(usbd: &USBD, event: Event) {
    defmt::debug!("USB: {} @ {=u64:tus}", event, dk::uptime_us());

    match event {
        Event::UsbReset => {
            // nothing to do here at the moment
        }

        Event::UsbEp0DataDone => todo!(),

        Event::UsbEp0Setup => {
            // TODO read USBD registers

            let wlengthh = usbd.wlengthh.read().bits() as u8;
            let wlengthl = usbd.wlengthl.read().bits() as u8;
            let windexh = usbd.windexh.read().bits() as u8;
            let windexl = usbd.windexl.read().bits() as u8;
            let wvalueh = usbd.wvalueh.read().bits() as u8;
            let wvaluel = usbd.wvaluel.read().bits() as u8;

            defmt::debug!(
                "RAW REGISTERS: wlengthh: 0b{=u8:08b}, wlengthl: 0b{=u8:08b},windexh: 0b{=u8:08b},\
                windexl: 0b{=u8:08b}, wvalueh: 0b{=u8:08b}, wvaluel: 0b{=u8:08b}",
                wlengthh,
                wlengthl,
                windexh,
                windexl,
                wvalueh,
                wvaluel
            );
            // the BMREQUESTTYPE register contains information about data recipient, transfer type and direction
            let bmrequesttype = dk::usbd::bmrequesttype(usbd);
            // the BREQUEST register stores the type of the current request (e.g. SET_ADDRESS, GET_DESCRIPTOR, ...)
            let brequest = dk::usbd::brequest(usbd);
            // wLength denotes the number of bytes to transfer (if any)
            // composed of a high register (WLENGTHH) and a low register (WLENGTHL)
            let wlength = dk::usbd::wlength(usbd);
            // wIndex is a generic index field whose meaning depends on the request type
            // composed of a high register (WINDEXH) and a low register (WINDEXL)
            let windex = dk::usbd::windex(usbd);
            // wValue is a generic parameter field meaning depends on the request type (e.g. contains the device
            // address in SET_ADDRESS requests)
            // composed of a high register (WVALUEH) and a low register (WVALUEL)
            let wvalue = dk::usbd::wvalue(usbd);

            defmt::debug!(
                    "SETUP: bmrequesttype: 0b{=u8:08b}, brequest: {=u8}, wlength: {=u16}, windex: 0x{=u16:04x}, wvalue: 0x{=u16:04x}",
                    bmrequesttype,
                    brequest,
                    wlength,
                    windex,
                    wvalue
                );

            let request = Request::parse(bmrequesttype, brequest, wvalue, windex, wlength)
                .expect("Error parsing request");
            match request {
                Request::GetDescriptor { descriptor, length }
                    if descriptor == Descriptor::Device =>
                {
                    // TODO modify `Request::parse()` in `nrf52-code/usb-lib/src/lib.rs`
                    // so that this branch is reached

                    defmt::info!("GET_DESCRIPTOR Device [length={}]", length);

                    defmt::println!("Goal reached; move to the next section");
                    dk::exit()
                }
                Request::SetAddress { .. } => {
                    // On macOS you'll get this request before the GET_DESCRIPTOR request so we
                    // need to catch it here. We'll properly handle this request later
                    // but for now it's OK to do nothing.
                }
                _ => unreachable!(), // we don't handle any other Requests
            }
        }
    }
}
