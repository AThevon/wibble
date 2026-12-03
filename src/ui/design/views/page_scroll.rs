//! A page's scrolling column, shared by the pages drawn as a list of
//! sections (the Settings page): a view the page's size
//! holding an overlay-scroller scroll view, no background, whose document
//! lays out downward. The page is told when it should lay itself out or
//! draw itself again: its size changed, or its light or dark, or the theme
//! worn. A hidden page is not told: it is marked, and told once shown, or
//! when it shows in other colors than it was last laid out in (the
//! appearance changed while another page was up).
//!
//! A page may ask for soft edges ([`PageScroll::set_edge_fade`]): what
//! goes on past the top or the bottom fades out over a short depth instead
//! of being cut flat, and only on a side where there is more to see, so
//! the fade also says the page scrolls.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSAutoresizingMaskOptions, NSClipView, NSScrollView, NSScrollerStyle, NSView};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_core_graphics::CGColor;
use objc2_foundation::{NSArray, NSNumber, NSPoint, NSRect, NSSize};
use objc2_quartz_core::{CAGradientLayer, CATransaction};

use crate::ui::design::palette::{self, Palette};

type Changed = RefCell<Option<Rc<dyn Fn()>>>;
/// The soft edges' mask and depth, once asked for.
type FadeState = Option<(Retained<CAGradientLayer>, f64)>;
type Fade = Rc<RefCell<FadeState>>;
/// What the page runs when it scrolls.
type Scrolled = Rc<Changed>;

#[derive(Default)]
pub struct PageScrollIvars {
    /// The size last told, so a frame set again unchanged tells nothing.
    width: Cell<f64>,
    height: Cell<f64>,
    changed: Changed,
    /// Something changed while it was hidden: tell the page once shown.
    stale: Cell<bool>,
    /// The palette of its last layout, to tell the page when it shows in
    /// another.
    drawn: Cell<Option<Palette>>,
}

define_class!(
    /// The page's view: tells its page when its size, its appearance or the
    /// theme changes.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibblePageScroll"]
    #[ivars = PageScrollIvars]
    pub struct PageScrollView;

    impl PageScrollView {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        #[unsafe(method(setFrameSize:))]
        fn set_frame_size(&self, size: NSSize) {
            // SAFETY: forwards the size to NSView, which resizes the scroll view.
            unsafe { msg_send![super(self), setFrameSize: size] }
            let ivars = self.ivars();
            let moved = (ivars.width.replace(size.width) - size.width).abs() >= 1.0;
            let grown = (ivars.height.replace(size.height) - size.height).abs() >= 1.0;
            if moved || grown {
                self.tell();
            }
        }

        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.tell();
        }

        #[unsafe(method(viewDidUnhide))]
        fn did_unhide(&self) {
            let ivars = self.ivars();
            let drawn = ivars.drawn.get();
            if ivars.stale.get() || drawn.is_some_and(|drawn| drawn != palette::for_view(self)) {
                self.tell();
            }
        }
    }
);

#[derive(Default)]
pub struct PageScrollerIvars {
    /// Run when its clip view moved: the soft edges follow.
    scrolled: RefCell<Option<Rc<dyn Fn()>>>,
}

define_class!(
    /// The scroll view, told when it scrolls.
    #[unsafe(super(NSScrollView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibblePageScroller"]
    #[ivars = PageScrollerIvars]
    pub struct PageScroller;

    impl PageScroller {
        #[unsafe(method(reflectScrolledClipView:))]
        fn reflect(&self, clip: &NSClipView) {
            // SAFETY: forwards to NSScrollView, which updates its scrollers.
            let _: () = unsafe { msg_send![super(self), reflectScrolledClipView: clip] };
            let scrolled = self.ivars().scrolled.borrow().clone();
            if let Some(scrolled) = scrolled {
                scrolled();
            }
        }
    }
);

define_class!(
    /// The column's document: rows lay out downward from its top.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "WibblePageDocument"]
    pub struct PageDocument;

    impl PageDocument {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }
    }
);

impl PageScrollView {
    /// Tells the page, its callback out of its cell first: what it runs
    /// may set it. Hidden, the page is only marked, to be told once shown.
    fn tell(&self) {
        if self.isHiddenOrHasHiddenAncestor() {
            self.ivars().stale.set(true);
            return;
        }
        self.ivars().stale.set(false);
        let changed = self.ivars().changed.borrow().clone();
        if let Some(changed) = changed {
            changed();
        }
    }
}

/// The column: [`view`](Self::view) goes on the sheet, rows go in
/// [`document`](Self::document) at y down from its top.
pub struct PageScroll {
    pub view: Retained<PageScrollView>,
    pub scroll: Retained<NSScrollView>,
    pub document: Retained<PageDocument>,
    /// The soft edges' mask and depth, once asked for.
    fade: Fade,
    /// What the page runs when it scrolls.
    scrolled: Scrolled,
}

impl PageScroll {
    pub fn new(mtm: MainThreadMarker, frame: NSRect) -> PageScroll {
        let sizable = NSAutoresizingMaskOptions::ViewWidthSizable
            | NSAutoresizingMaskOptions::ViewHeightSizable;
        let this = PageScrollView::alloc(mtm).set_ivars(PageScrollIvars {
            width: Cell::new(frame.size.width),
            height: Cell::new(frame.size.height),
            changed: RefCell::new(None),
            stale: Cell::new(false),
            drawn: Cell::new(None),
        });
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let view: Retained<PageScrollView> =
            unsafe { msg_send![super(this), initWithFrame: frame] };
        view.setAutoresizingMask(sizable);
        let scroller = PageScroller::alloc(mtm).set_ivars(PageScrollerIvars::default());
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let scroller: Retained<PageScroller> =
            unsafe { msg_send![super(scroller), initWithFrame: view.bounds()] };
        // Up and down only, its bar over the page and only while scrolling;
        // the sheet under it shows through.
        scroller.setHasVerticalScroller(true);
        scroller.setAutohidesScrollers(true);
        scroller.setScrollerStyle(NSScrollerStyle::Overlay);
        scroller.setDrawsBackground(false);
        scroller.setAutoresizingMask(sizable);
        let size = NSSize::new(scroller.contentSize().width, 0.0);
        let document = PageDocument::alloc(mtm).set_ivars(());
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), size);
        // SAFETY: `initWithFrame:` runs once, on memory just allocated for this view.
        let document: Retained<PageDocument> =
            unsafe { msg_send![super(document), initWithFrame: frame] };
        document.setAutoresizingMask(NSAutoresizingMaskOptions::ViewWidthSizable);
        scroller.setDocumentView(Some(&document));
        view.addSubview(&scroller);
        palette::watch(&*view, PageScrollView::tell);
        let fade: Fade = Rc::default();
        let scrolled: Scrolled = Rc::default();
        {
            let fade = Rc::downgrade(&fade);
            let page = Rc::downgrade(&scrolled);
            let weak = objc2::rc::Weak::from_retained(&scroller);
            scroller.ivars().scrolled.replace(Some(Rc::new(move || {
                if let (Some(fade), Some(scroller)) = (fade.upgrade(), weak.load()) {
                    paint_fade(&scroller, &fade.borrow());
                }
                let page = page.upgrade().and_then(|page| page.borrow().clone());
                if let Some(page) = page {
                    page();
                }
            })));
        }
        PageScroll {
            view,
            scroll: Retained::into_super(scroller),
            document,
            fade,
            scrolled,
        }
    }

    /// Runs `scrolled` whenever the column scrolls.
    pub fn set_scrolled(&self, scrolled: impl Fn() + 'static) {
        self.scrolled.replace(Some(Rc::new(scrolled)));
    }

    /// Whether more of the document is below what shows.
    pub fn more_below(&self) -> bool {
        let doc = self.document.frame().size.height;
        doc - self.offset() - self.visible_height() > 0.5
    }

    /// Soft edges `depth` deep where there is more to see (0: none).
    pub fn set_edge_fade(&self, depth: f64) {
        if depth <= 0.0 {
            if let Some(layer) = self.scroll.layer() {
                // SAFETY: no mask: the layer draws whole again.
                unsafe { layer.setMask(None) };
            }
            self.fade.replace(None);
            return;
        }
        self.scroll.setWantsLayer(true);
        let mask = CAGradientLayer::new();
        if let Some(layer) = self.scroll.layer() {
            // SAFETY: the mask is a plain layer kept alive by `fade`.
            unsafe { layer.setMask(Some(&mask)) };
        }
        self.fade.replace(Some((mask, depth)));
        paint_fade(&self.scroll, &self.fade.borrow());
    }

    /// Runs `changed` whenever the page should lay itself out or draw
    /// itself again: a new size, light or dark, or theme.
    pub fn set_changed(&self, changed: impl Fn() + 'static) {
        self.view.ivars().changed.replace(Some(Rc::new(changed)));
    }

    /// Empties the document.
    pub fn clear(&self) {
        for view in self.document.subviews().iter() {
            view.removeFromSuperview();
        }
    }

    /// The width the document has, the scroller over it.
    pub fn width(&self) -> f64 {
        self.scroll.contentSize().width
    }

    /// The height of what shows without scrolling.
    pub fn visible_height(&self) -> f64 {
        self.scroll.contentSize().height
    }

    /// Ends a layout: the document is `height` tall, at least what shows.
    pub fn finish(&self, height: f64) {
        self.view
            .ivars()
            .drawn
            .set(Some(palette::for_view(&self.view)));
        let height = height.max(self.visible_height());
        self.document
            .setFrameSize(NSSize::new(self.width(), height));
        paint_fade(&self.scroll, &self.fade.borrow());
    }

    /// Scrolls so `y` (from the document's top) is at the top, as far as
    /// the document goes.
    pub fn scroll_to(&self, y: f64) {
        let room = self.document.frame().size.height - self.visible_height();
        self.document
            .scrollPoint(NSPoint::new(0.0, y.clamp(0.0, room.max(0.0))));
    }

    /// How far it is scrolled: the document's y at the top.
    pub fn offset(&self) -> f64 {
        self.scroll.contentView().bounds().origin.y
    }
}

/// The soft edges of `scroll` as it stands: faded at the top once scrolled
/// down, at the bottom while more is below, its mask the size it is.
fn paint_fade(scroll: &NSScrollView, fade: &FadeState) {
    let Some((mask, depth)) = fade else {
        return;
    };
    let bounds = scroll.bounds();
    let height = bounds.size.height.max(1.0);
    let offset = scroll.contentView().bounds().origin.y;
    let below = scroll
        .documentView()
        .map_or(0.0, |doc| doc.frame().size.height)
        - offset
        - height;
    let share = (depth / height).min(0.45);
    let alpha = |faded: bool| if faded { 0.0 } else { 1.0 };
    let (top, bottom) = (alpha(offset > 0.5), alpha(below > 0.5));
    let color = |a: f64| CGColor::new_srgb(0.0, 0.0, 0.0, a);
    let colors = [color(top), color(1.0), color(1.0), color(bottom)];
    let colors: Vec<&objc2::runtime::AnyObject> = colors
        .iter()
        .map(|c| {
            let c: &CGColor = c;
            // SAFETY: a CGColor is an Objective-C object, as CALayer takes it.
            unsafe { &*(c as *const CGColor as *const objc2::runtime::AnyObject) }
        })
        .collect();
    let locations = [0.0, share, 1.0 - share, 1.0].map(NSNumber::new_f64);
    CATransaction::begin();
    CATransaction::setDisableActions(true);
    mask.setFrame(CGRect::new(
        CGPoint::new(0.0, 0.0),
        CGSize::new(bounds.size.width, height),
    ));
    // The first colour at the top: where the top is depends on whether
    // AppKit flipped the scroll view's layer under its flipped page.
    let flipped = scroll
        .layer()
        .is_some_and(|layer| layer.isGeometryFlipped());
    let (start, end) = if flipped { (0.0, 1.0) } else { (1.0, 0.0) };
    mask.setStartPoint(CGPoint::new(0.5, start));
    mask.setEndPoint(CGPoint::new(0.5, end));
    // SAFETY: an array of CGColors, as `colors` takes.
    unsafe { mask.setColors(Some(&NSArray::from_slice(&colors))) };
    mask.setLocations(Some(&NSArray::from_retained_slice(&locations)));
    CATransaction::commit();
}
