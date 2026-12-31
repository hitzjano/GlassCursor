//! Glass cursor for Windows 11.
//!
//! Reads the pixels below the pointer, bends them like a drop of glass and hands the
//! result to Windows as the new image of the current system cursor. Windows still moves
//! the pointer itself, so it never lags behind the mouse.
#![cfg_attr(windows, windows_subsystem = "windows")]
#![cfg_attr(not(windows), allow(dead_code))]

mod lens;
#[cfg(windows)]
mod win;

struct Options {
    size: usize,
    strength: f32,
    stop: bool,
}

fn options(args: impl Iterator<Item = String>) -> Options {
    let mut o = Options { size: 32, strength: 1.2, stop: false };
    let mut args = args.peekable();
    while let Some(a) = args.next() {
        let mut number = |low: f32, high: f32| {
            let v = args.peek()?.parse::<f32>().ok()?;
            args.next();
            v.is_finite().then(|| v.clamp(low, high))
        };
        match a.as_str() {
            "--size" => o.size = number(24.0, 96.0).map_or(o.size, |v| v as usize),
            "--strength" => o.strength = number(0.0, 200.0).map_or(o.strength, |v| v / 100.0),
            "--stop" => o.stop = true,
            _ => {}
        }
    }
    o
}

/// Decides when the pointer is too fast for live glass.
#[derive(Default)]
struct Pace {
    fast: bool,
    calm: f32,
    way: f32,
    time: f32,
}

impl Pace {
    /// Pixels per second at 100 % scaling. The gap keeps the picture from switching back and forth.
    const FAST: f32 = 1200.0;
    const SLOW: f32 = 500.0;
    /// Seconds the pointer has to be slow before the live glass returns
    const HOLD: f32 = 0.06;

    /// The pointer went this far in this time. True: too fast.
    fn moved(&mut self, pixels: f32, seconds: f32) -> bool {
        self.way += pixels;
        self.time += seconds;
        // The mouse may report less often than the screen refreshes
        if self.time < 0.008 {
            return self.fast;
        }
        let (speed, seconds) = (self.way / self.time, self.time);
        (self.way, self.time) = (0.0, 0.0);
        if speed > Self::FAST {
            self.fast = true;
        }
        self.calm = if speed < Self::SLOW { self.calm + seconds } else { 0.0 };
        if self.calm >= Self::HOLD {
            self.fast = false;
        }
        self.fast
    }
}

#[cfg(windows)]
fn main() {
    app::run(options(std::env::args().skip(1)));
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Glass cursor runs on Windows only.");
}

#[cfg(windows)]
mod app {
    use crate::lens::{Lens, Shape};
    use crate::win::*;
    use crate::{Options, Pace};
    use std::ptr::{null, null_mut};
    use std::time::{Duration, Instant};

    /// Numbers of the system cursors (OCR_NORMAL and so on)
    const SYSTEM: [(u32, Shape); 14] = [
        (32512, Shape::Arrow),
        (32513, Shape::Text),
        (32514, Shape::Wait),
        (32515, Shape::Cross),
        (32516, Shape::Up),
        (32642, Shape::SizeNWSE),
        (32643, Shape::SizeNESW),
        (32644, Shape::SizeWE),
        (32645, Shape::SizeNS),
        (32646, Shape::Move),
        (32648, Shape::No),
        (32649, Shape::Hand),
        (32650, Shape::Progress),
        (32651, Shape::Help),
    ];
    const SRCCOPY: u32 = 0x00CC_0020;
    const ERROR_ALREADY_EXISTS: u32 = 183;

    /// Loads the user's own cursors again.
    fn restore() {
        const SPI_SETCURSORS: u32 = 0x57;
        unsafe { SystemParametersInfoW(SPI_SETCURSORS, 0, null_mut(), 0) };
    }

    /// A square bitmap whose pixels can be read and written directly.
    struct Bitmap {
        handle: Handle,
        bits: *mut u32,
        size: usize,
    }

    impl Bitmap {
        fn new(size: usize) -> Option<Bitmap> {
            let header = BITMAPINFOHEADER {
                size: 40,
                width: size as i32,
                height: -(size as i32), // first row on top
                planes: 1,
                bit_count: 32,
                ..Default::default()
            };
            let mut bits = null_mut();
            let handle = unsafe { CreateDIBSection(null_mut(), &header, 0, &mut bits, null_mut(), 0) };
            (!handle.is_null() && !bits.is_null()).then_some(Bitmap { handle, bits, size })
        }

        fn pixels(&mut self) -> &mut [u32] {
            unsafe { std::slice::from_raw_parts_mut(self.bits, self.size * self.size) }
        }
    }

    impl Drop for Bitmap {
        fn drop(&mut self) {
            unsafe { DeleteObject(self.handle) };
        }
    }

    /// Everything that belongs to the cursor shape on the screen.
    struct Glass {
        id: u32,
        lens: Lens,
        screen: Bitmap,
        image: Bitmap,
        mask: Handle,
        seen: Vec<u32>,
        ready: bool,
        frosted: bool,
    }

    impl Glass {
        fn new(id: u32, shape: Shape, size: usize, strength: f32) -> Option<Glass> {
            let lens = Lens::new(shape, size, strength);
            let empty = vec![0u8; size.div_ceil(16) * 2 * size];
            Some(Glass {
                id,
                screen: Bitmap::new(lens.field())?,
                image: Bitmap::new(size)?,
                mask: unsafe { CreateBitmap(size as i32, size as i32, 1, 1, empty.as_ptr().cast()) },
                seen: vec![0; lens.field() * lens.field()],
                ready: false,
                frosted: false,
                lens,
            })
        }

        /// True if reading the screen already waited for the next screen refresh.
        fn update(&mut self, memory: Handle, at: POINT, phase: f32) -> bool {
            let field = self.lens.field() as i32;
            let (hx, hy) = self.lens.hotspot;
            let margin = self.lens.margin as i32;
            let started = Instant::now();
            let copied = unsafe {
                let desktop = GetDC(null_mut());
                let old = SelectObject(memory, self.screen.handle);
                let (x, y) = (at.x - hx - margin, at.y - hy - margin);
                // The cursor itself is never part of this copy
                let ok = BitBlt(memory, 0, 0, field, field, desktop, x, y, SRCCOPY);
                GdiFlush();
                SelectObject(memory, old);
                ReleaseDC(null_mut(), desktop);
                ok != 0
            };
            let waited = started.elapsed() > Duration::from_millis(4);
            // Fails on the lock screen, for example
            if !copied {
                return waited;
            }
            let screen = self.screen.pixels();
            for p in screen.iter_mut() {
                *p &= 0xff_ffff;
            }
            if self.ready && !self.lens.shape.animated() && *screen == self.seen[..] {
                return waited;
            }
            self.seen.copy_from_slice(screen);
            self.lens.draw(&self.seen, phase, self.image.pixels());
            self.ready = self.show();
            if self.ready {
                self.frosted = false;
            }
            waited
        }

        /// Shows one fixed, clearly visible picture. Swapping pictures during fast movements may flicker.
        fn frost(&mut self) {
            if !self.frosted {
                self.image.pixels().copy_from_slice(&self.lens.frosted);
                self.frosted = self.show();
                self.ready = false;
            }
        }

        /// Hands the image to Windows.
        fn show(&self) -> bool {
            let (hx, hy) = self.lens.hotspot;
            let info = ICONINFO {
                is_icon: 0,
                x_hotspot: hx as u32,
                y_hotspot: hy as u32,
                mask: self.mask,
                colour: self.image.handle,
            };
            unsafe {
                let cursor = CreateIconIndirect(&info);
                // Windows takes over the cursor and frees it
                !cursor.is_null() && SetSystemCursor(cursor, self.id) != 0
            }
        }
    }

    impl Drop for Glass {
        fn drop(&mut self) {
            unsafe { DeleteObject(self.mask) };
        }
    }

    fn scale(at: POINT) -> f32 {
        const NEAREST: u32 = 2;
        let (mut x, mut y) = (96, 96);
        unsafe { GetDpiForMonitor(MonitorFromPoint(at, NEAREST), 0, &mut x, &mut y) };
        x as f32 / 96.0
    }

    /// Wakes the program up when the mouse moves, so it can sleep the rest of the time.
    fn listen() {
        const MESSAGE_ONLY: isize = -3;
        const INPUT_SINK: u32 = 0x100;
        let class: Vec<u16> = "Static\0".encode_utf16().collect();
        unsafe {
            let window = CreateWindowExW(
                0,
                class.as_ptr(),
                null(),
                0,
                0,
                0,
                0,
                0,
                MESSAGE_ONLY,
                null_mut(),
                null_mut(),
                null_mut(),
            );
            let mouse = RAWINPUTDEVICE { page: 1, usage: 2, flags: INPUT_SINK, target: window };
            RegisterRawInputDevices(&mouse, 1, size_of::<RAWINPUTDEVICE>() as u32);
        }
    }

    /// Sleeps until the next frame, the next mouse movement or `millis`. True: time to quit.
    fn wait(quit: Handle, millis: u32) -> bool {
        const QS_ALLINPUT: u32 = 0x4FF;
        unsafe {
            let woken = MsgWaitForMultipleObjects(1, &quit, 0, millis, QS_ALLINPUT);
            let mut message: MSG = std::mem::zeroed();
            while PeekMessageW(&mut message, null_mut(), 0, 0, 1) != 0 {
                DispatchMessageW(&message);
            }
            woken == 0
        }
    }

    pub fn run(options: Options) {
        let name: Vec<u16> = "Local\\GlassCursor\0".encode_utf16().collect();
        let quit = unsafe { CreateEventW(null_mut(), 1, 0, name.as_ptr()) };
        let running = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
        if options.stop {
            unsafe { SetEvent(quit) };
            // Also brings the cursors back if the program was killed
            if !running {
                restore();
            }
            return;
        }
        if running || quit.is_null() {
            return;
        }
        std::panic::set_hook(Box::new(|_| restore()));
        const PER_MONITOR_V2: isize = -4;
        unsafe { SetProcessDpiAwarenessContext(PER_MONITOR_V2) };
        listen();

        let handles = SYSTEM.map(|(id, shape)| (unsafe { LoadCursorW(null_mut(), id as usize) }, id, shape));
        let memory = unsafe { CreateCompatibleDC(null_mut()) };
        let started = Instant::now();
        let mut moved = Instant::now();
        let mut last = POINT::default();
        let mut glasses: Vec<Glass> = Vec::new();
        let mut size = 0;
        let mut pace = Pace::default();
        let mut looked = Instant::now();

        loop {
            let mut info =
                CURSORINFO { size: size_of::<CURSORINFO>() as u32, flags: 0, cursor: null_mut(), position: last };
            const SHOWING: u32 = 1;
            let known = unsafe { GetCursorInfo(&mut info) } != 0 && info.flags == SHOWING;
            // Programs with a cursor of their own keep it
            let current = handles.iter().find(|h| known && h.0 == info.cursor);
            let (mut animated, mut waited) = (false, false);
            if let Some(&(_, id, shape)) = current {
                let zoom = scale(info.position);
                let way = ((info.position.x - last.x) as f32).hypot((info.position.y - last.y) as f32);
                let fast = pace.moved(way / zoom, looked.elapsed().as_secs_f32());
                looked = Instant::now();
                if info.position != last {
                    last = info.position;
                    moved = Instant::now();
                }
                let wanted = (options.size as f32 * zoom).round() as usize;
                if wanted != size {
                    size = wanted;
                    glasses.clear();
                }
                if !glasses.iter().any(|g| g.id == id) {
                    glasses.extend(Glass::new(id, shape, size, options.strength));
                }
                if let Some(glass) = glasses.iter_mut().find(|g| g.id == id) {
                    if fast {
                        glass.frost();
                    } else {
                        waited = glass.update(memory, last, started.elapsed().as_secs_f32().fract());
                    }
                }
                animated = shape.animated();
            }

            let active = current.is_some() && moved.elapsed() < Duration::from_millis(250);
            let stop = if active {
                // One picture per screen refresh is enough
                let before = Instant::now();
                if !waited && (unsafe { DwmFlush() } != 0 || before.elapsed() < Duration::from_millis(2)) {
                    unsafe { Sleep(8) };
                }
                wait(quit, 0)
            } else {
                // Something below the resting pointer may still change
                wait(quit, if animated { 33 } else { 100 })
            };
            if stop {
                break;
            }
        }
        unsafe { DeleteDC(memory) };
        restore();
    }
}

#[cfg(test)]
mod tests {
    use super::{options, Pace};

    #[test]
    fn reads_options() {
        let parse = |s: &str| options(s.split_whitespace().map(String::from));
        let o = parse("--size 48 --strength 80");
        assert_eq!((o.size, o.strength, o.stop), (48, 0.8, false));
        let o = parse("--size 9000 --strength x --stop");
        assert_eq!((o.size, o.strength, o.stop), (96, 1.2, true));
    }

    #[test]
    fn fast_pointer_turns_frosted_and_back() {
        for hertz in [60.0, 144.0, 240.0] {
            let frame = 1.0 / hertz;
            let mut pace = Pace::default();
            assert!(!pace.moved(400.0 * frame, frame));
            assert!((0..3).any(|_| pace.moved(3000.0 * frame, frame)));
            assert!((0..3).all(|_| pace.moved(3000.0 * frame, frame)));
            // In between it stays as it is
            assert!((0..100).all(|_| pace.moved(800.0 * frame, frame)));
            // A single quiet frame is not enough
            assert!(pace.moved(0.0, frame));
            assert!((0..30).any(|_| !pace.moved(0.0, frame)));
            assert!((0..100).all(|_| !pace.moved(800.0 * frame, frame)));
        }
    }
}
