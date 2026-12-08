use std::error::Error;

use x11rb::connection::Connection;
use x11rb::protocol::xproto::{
    AtomEnum, ConnectionExt, CreateWindowAux, EventMask, PropMode, SelectionNotifyEvent,
    SelectionRequestEvent, WindowClass, SELECTION_NOTIFY_EVENT,
};
use x11rb::protocol::Event;
use x11rb::wrapper::ConnectionExt as _;
use x11rb::{COPY_FROM_PARENT, CURRENT_TIME, NONE};

use super::Unavailable;

const PASSWORD_HINT: &[u8] = b"secret";

x11rb::atom_manager! {
    Atoms: AtomsCookie {
        CLIPBOARD,
        TARGETS,
        UTF8_STRING,
        TEXT,
        TEXT_PLAIN: b"text/plain",
        TEXT_PLAIN_UTF8: b"text/plain;charset=utf-8",
        PASSWORD_MANAGER_HINT: b"x-kde-passwordManagerHint",
    }
}

pub fn hold(text: &str, acknowledge: fn() -> bool) -> Result<(), Unavailable> {
    let (connection, screen) = x11rb::connect(None).map_err(|_| Unavailable)?;
    serve(&connection, screen, text, acknowledge).map_err(|_| Unavailable)
}

fn serve(
    connection: &impl Connection,
    screen: usize,
    text: &str,
    acknowledge: fn() -> bool,
) -> Result<(), Box<dyn Error>> {
    let root = connection.setup().roots[screen].root;
    let window = connection.generate_id()?;
    connection.create_window(
        0,
        window,
        root,
        0,
        0,
        1,
        1,
        0,
        WindowClass::INPUT_ONLY,
        COPY_FROM_PARENT,
        &CreateWindowAux::new(),
    )?;
    let atoms = Atoms::new(connection)?.reply()?;
    connection.set_selection_owner(window, atoms.CLIPBOARD, CURRENT_TIME)?;
    let owner = connection
        .get_selection_owner(atoms.CLIPBOARD)?
        .reply()?
        .owner;
    if owner != window || !acknowledge() {
        return Ok(());
    }
    loop {
        match connection.wait_for_event()? {
            Event::SelectionClear(event) if event.selection == atoms.CLIPBOARD => return Ok(()),
            Event::SelectionRequest(request) => answer(connection, &atoms, text, &request)?,
            _ => {}
        }
    }
}

fn answer(
    connection: &impl Connection,
    atoms: &Atoms,
    text: &str,
    request: &SelectionRequestEvent,
) -> Result<(), Box<dyn Error>> {
    let property = if request.property == NONE {
        request.target
    } else {
        request.property
    };
    let target = request.target;
    let requestor = request.requestor;
    let stored = if request.selection != atoms.CLIPBOARD {
        false
    } else if target == atoms.TARGETS {
        let targets = [
            atoms.TARGETS,
            atoms.UTF8_STRING,
            AtomEnum::STRING.into(),
            atoms.TEXT,
            atoms.TEXT_PLAIN,
            atoms.TEXT_PLAIN_UTF8,
            atoms.PASSWORD_MANAGER_HINT,
        ];
        connection.change_property32(
            PropMode::REPLACE,
            requestor,
            property,
            AtomEnum::ATOM,
            &targets,
        )?;
        true
    } else if [atoms.UTF8_STRING, atoms.TEXT, atoms.TEXT_PLAIN_UTF8].contains(&target) {
        connection.change_property8(
            PropMode::REPLACE,
            requestor,
            property,
            atoms.UTF8_STRING,
            text.as_bytes(),
        )?;
        true
    } else if target == u32::from(AtomEnum::STRING) || target == atoms.TEXT_PLAIN {
        connection.change_property8(
            PropMode::REPLACE,
            requestor,
            property,
            AtomEnum::STRING,
            text.as_bytes(),
        )?;
        true
    } else if target == atoms.PASSWORD_MANAGER_HINT {
        connection.change_property8(
            PropMode::REPLACE,
            requestor,
            property,
            atoms.PASSWORD_MANAGER_HINT,
            PASSWORD_HINT,
        )?;
        true
    } else {
        false
    };
    let notice = SelectionNotifyEvent {
        response_type: SELECTION_NOTIFY_EVENT,
        sequence: 0,
        time: request.time,
        requestor,
        selection: request.selection,
        target,
        property: if stored { property } else { NONE },
    };
    connection.send_event(false, requestor, EventMask::NO_EVENT, notice)?;
    connection.flush()?;
    Ok(())
}
