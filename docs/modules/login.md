# Open at login

Module id `login` (`src/modules/login/`).

## What it does

Opens Wibble by itself when you start your Mac, so the wibble is back on
the desktop without you looking for it. One switch, on Settings ›
General › Startup: **Open Wibble at login**. It is macOS's own login item
for the app: the switch shows what macOS says, and follows a change made
in System Settings › General › Login Items.

Nothing is registered until you say yes: the switch here, or the step of
the welcome that proposes it ("Open Wibble at login?", with "Open at
login" chosen and "Not now" under it; macOS hears of it only when you
continue from that step with it chosen). A welcome run again shows it as
it is now.

## What it uses

`SMAppService.mainApp` (ServiceManagement, macOS 13 and later), through
the Objective-C runtime: `register`, `unregister`, `status`, and
`openSystemSettingsLoginItems` for the button below. No helper app, no
launch agent file, nothing written by Wibble: macOS keeps the item, and
lists Wibble under "Open at Login".

## Its states

| macOS says | The page shows |
|---|---|
| not registered | the switch, off |
| enabled | the switch, on |
| requires approval | the switch on, and a row "macOS is waiting for you": allow Wibble in System Settings, General, Login Items, with a button **Open Login Items** |
| not found | the switch, off: macOS answers so for an app it was never asked to open, too, so turning it on is what tells. Only if macOS then refuses does the page say it does not see Wibble as an app it can open at login, and what to check |

A change macOS refuses is said under the switch, with macOS's reason.
macOS is asked again each time the page opens.

Only the app in an Applications folder (`/Applications`, or the one in
your home folder) can open at login. Anywhere else there is no switch and
macOS is never asked: from the disk image or from the temporary copy
macOS makes of an app opened before it was moved, the page says to move
Wibble first (`docs/using.md`, "Installing"); from the checkout
(`cargo run`), that only the app can. The welcome leaves its step out
there too.

## Settings

None of its own: the state is macOS's.

## Safe boot

With `WIBBLE_SAFE_BOOT=1`, or with `WIBBLE_SUPPORT_DIR` set, the login
item is never read nor changed, and the page says so in place of the
switch. Tests and examples run outside a bundle:
they never reach it either (`install::Seat::Loose`).

## Permission

None. macOS may show its own notice the first time ("Wibble added an item
that will open at login").
