//! Test fixtures for the PDF Knife functional / parity / on-device tests.
//!
//! Every fixture is generated from code (lopdf), so the tests do not depend on
//! binary files of unknown origin. `cargo run -p pdfknife-android-bridge --example make_fixtures <dir>`
//! writes the same files to disk (used for the bundled emulator-test PDF).
#![allow(dead_code)]

use lopdf::content::{Content, Operation};
use lopdf::{Dictionary, Document, Object, ObjectId, Stream, StringFormat, dictionary};
use std::path::{Path, PathBuf};

pub const PASSWORD: &str = "secret";

fn op(name: &str, operands: Vec<Object>) -> Operation {
    Operation::new(name, operands)
}
fn n(v: f32) -> Object {
    Object::Real(v)
}
fn i(v: i64) -> Object {
    Object::Integer(v)
}
fn name(v: &str) -> Object {
    Object::Name(v.as_bytes().to_vec())
}
fn s(v: &str) -> Object {
    Object::String(v.as_bytes().to_vec(), StringFormat::Literal)
}

fn text(ops: &mut Vec<Operation>, font: &str, size: f32, x: f32, y: f32, t: &str) {
    ops.push(op("BT", vec![]));
    ops.push(op("Tf", vec![name(font), n(size)]));
    ops.push(op("Td", vec![n(x), n(y)]));
    ops.push(op("Tj", vec![s(t)]));
    ops.push(op("ET", vec![]));
}

struct Builder {
    doc: Document,
    pages_id: ObjectId,
    kids: Vec<Object>,
}

impl Builder {
    fn new() -> Self {
        let mut doc = Document::with_version("1.7");
        let pages_id = doc.new_object_id();
        Builder { doc, pages_id, kids: vec![] }
    }

    fn font(&mut self) -> ObjectId {
        self.doc.add_object(dictionary! {
            "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica", "Encoding" => "WinAnsiEncoding",
        })
    }

    fn gs(&mut self, ca: f32) -> ObjectId {
        self.doc.add_object(dictionary! {"Type" => "ExtGState", "ca" => n(ca), "CA" => n(ca)})
    }

    /// 2×2 RGB image, optionally with an SMask (alpha channel).
    fn image(&mut self, smask: bool) -> ObjectId {
        let mut dict = dictionary! {
            "Type" => "XObject", "Subtype" => "Image", "Width" => 2, "Height" => 2,
            "ColorSpace" => "DeviceRGB", "BitsPerComponent" => 8,
        };
        if smask {
            let m = self.doc.add_object(Stream::new(
                dictionary! {"Type" => "XObject", "Subtype" => "Image", "Width" => 2, "Height" => 2,
                "ColorSpace" => "DeviceGray", "BitsPerComponent" => 8},
                vec![0x40, 0x80, 0xC0, 0xFF],
            ));
            dict.set("SMask", m);
        }
        self.doc.add_object(Stream::new(dict, vec![255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 255]))
    }

    /// A fake (but well-formed enough) JPEG stream: DCTDecode streams are extracted byte-for-byte.
    fn jpeg(&mut self) -> ObjectId {
        let mut data = vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, b'J', b'F', b'I', b'F', 0];
        data.extend_from_slice(b"PDFKNIFE-JPEG-PAYLOAD");
        data.extend_from_slice(&[0xFF, 0xD9]);
        let mut st = Stream::new(
            dictionary! {"Type" => "XObject", "Subtype" => "Image", "Width" => 1, "Height" => 1,
            "ColorSpace" => "DeviceRGB", "BitsPerComponent" => 8, "Filter" => "DCTDecode"},
            data,
        );
        st.allows_compression = false;
        self.doc.add_object(st)
    }

    fn form_xobject(&mut self, extra: Dictionary, content: Vec<Operation>, font: ObjectId) -> ObjectId {
        let mut dict = dictionary! {
            "Type" => "XObject", "Subtype" => "Form", "BBox" => vec![i(0), i(0), i(200), i(200)],
            "Resources" => dictionary! {"Font" => dictionary! {"F1" => font}},
        };
        for (k, v) in extra.iter() {
            dict.set(k.clone(), v.clone());
        }
        self.doc.add_object(Stream::new(dict, Content { operations: content }.encode().unwrap()))
    }

    fn page(&mut self, ops: Vec<Operation>, resources: Dictionary, extra: Dictionary) -> ObjectId {
        let content_id = self.doc.add_object(Stream::new(dictionary! {}, Content { operations: ops }.encode().unwrap()));
        let mut dict = dictionary! {
            "Type" => "Page", "Parent" => self.pages_id, "Contents" => content_id,
            "Resources" => resources, "MediaBox" => vec![i(0), i(0), i(595), i(842)],
        };
        for (k, v) in extra.iter() {
            dict.set(k.clone(), v.clone());
        }
        let id = self.doc.add_object(dict);
        self.kids.push(id.into());
        id
    }

    fn finish(mut self, catalog_extra: Dictionary, info: Option<Dictionary>) -> Document {
        let count = self.kids.len() as i64;
        self.doc.objects.insert(
            self.pages_id,
            Object::Dictionary(dictionary! {"Type" => "Pages", "Kids" => self.kids, "Count" => count}),
        );
        let mut cat = dictionary! {"Type" => "Catalog", "Pages" => self.pages_id};
        for (k, v) in catalog_extra.iter() {
            cat.set(k.clone(), v.clone());
        }
        let catalog_id = self.doc.add_object(cat);
        self.doc.trailer.set("Root", catalog_id);
        if let Some(info) = info {
            let info_id = self.doc.add_object(info);
            self.doc.trailer.set("Info", info_id);
        }
        let id = Object::String(b"pdfknife-fixture".to_vec(), StringFormat::Hexadecimal);
        self.doc.trailer.set("ID", vec![id.clone(), id]);
        self.doc
    }
}

/// Five pages of ordinary text with a large heading per page, an Info dictionary,
/// a plain image (Im0), a JPEG image (ImJ) and a low-opacity rotated text watermark
/// ("CONFIDENTIAL") on every page.
pub fn basic() -> Document {
    let mut b = Builder::new();
    let font = b.font();
    let gs = b.gs(0.3);
    let im0 = b.image(false);
    let imj = b.jpeg();
    for p in 1..=5 {
        let mut ops = vec![];
        text(&mut ops, "F1", 26.0, 72.0, 760.0, &format!("Chapter {p} Overview"));
        text(&mut ops, "F1", 12.0, 72.0, 720.0, &format!("Hello PDF Knife page {p} body text"));
        text(&mut ops, "F1", 12.0, 72.0, 700.0, "Second line of ordinary text");
        ops.push(op("q", vec![]));
        ops.push(op("cm", vec![n(40.0), n(0.0), n(0.0), n(40.0), n(72.0), n(600.0)]));
        ops.push(op("Do", vec![name("Im0")]));
        ops.push(op("Q", vec![]));
        // text watermark: low opacity + rotated text matrix
        ops.push(op("q", vec![]));
        ops.push(op("gs", vec![name("GS1")]));
        ops.push(op("BT", vec![]));
        ops.push(op("Tf", vec![name("F1"), n(60.0)]));
        ops.push(op("Tm", vec![n(0.7071), n(0.7071), n(-0.7071), n(0.7071), n(150.0), n(250.0)]));
        ops.push(op("Tj", vec![s("CONFIDENTIAL")]));
        ops.push(op("ET", vec![]));
        ops.push(op("Q", vec![]));
        let res = dictionary! {
            "Font" => dictionary! {"F1" => font},
            "ExtGState" => dictionary! {"GS1" => gs},
            "XObject" => dictionary! {"Im0" => im0, "ImJ" => imj},
        };
        b.page(ops, res, dictionary! {});
    }
    b.finish(
        dictionary! {},
        Some(dictionary! {
            "Title" => Object::string_literal("PDF Knife fixture"),
            "Author" => Object::string_literal("pdf-knife-android tests"),
            "Producer" => Object::string_literal("lopdf"),
        }),
    )
}

/// One page carrying every watermark kind the tool detects, each in its own block and
/// marked with a unique value so a test can tell exactly what was removed,
/// plus ordinary content that must survive. Page 2 repeats the text watermark.
///
/// markers (in the decoded page-1 content):
///   text     : "CONFIDENTIAL"           (q gs<0.8 + rotated Tm + Tj)
///   artifact : "DRAFT-ARTIFACT"         (/Artifact <</Subtype /Watermark>> BDC … EMC)
///   curve    : first point 1.25 1.5     (q gs<0.8 + c-curves + f)
///   path     : rect 11 22 133 144 re    (q gs<0.8 + re f)
///   trace    : cm 1 0 0 1 7.77 8.88     (q gs ca=0.1 + cm only)
///   image    : /ImWm Do                 (image with SMask)
///   pattern  : /FmWm Do                 (Form XObject, PieceInfo Private /Watermark)
///   keep     : "Normal body text", "SECRETX" (plain q BT Tj), /ImOk Do, /FmHidden Do
/// annotations on page 1: Watermark, Stamp (removed) + Text note "Reviewer note" (kept)
/// AcroForm fields: "watermark_field" (keyword) + "customer_name" (kept)
pub fn watermarks() -> Document {
    let mut b = Builder::new();
    let font = b.font();
    let gs_low = b.gs(0.3);
    let gs_vlow = b.gs(0.1);
    let im_ok = b.image(false);
    let im_wm = b.image(true);
    let fm_wm = b.form_xobject(
        dictionary! {"PieceInfo" => dictionary! {"ADBE_CompoundType" => dictionary! {"Private" => "Watermark"}}},
        {
            let mut o = vec![];
            text(&mut o, "F1", 40.0, 10.0, 10.0, "PATTERNMARK");
            o
        },
        font,
    );
    let fm_hidden = b.form_xobject(
        dictionary! {},
        {
            let mut o = vec![];
            text(&mut o, "F1", 10.0, 10.0, 10.0, "HIDDENMARK");
            o
        },
        font,
    );

    let page_ops = |with_all: bool| {
        let mut ops = vec![];
        text(&mut ops, "F1", 12.0, 72.0, 760.0, "Normal body text");
        // plain (not a watermark) text block used by --stream-search tests
        ops.push(op("q", vec![]));
        text(&mut ops, "F1", 12.0, 72.0, 740.0, "SECRETX");
        ops.push(op("Q", vec![]));
        // text watermark
        ops.push(op("q", vec![]));
        ops.push(op("gs", vec![name("GSlow")]));
        ops.push(op("BT", vec![]));
        ops.push(op("Tf", vec![name("F1"), n(60.0)]));
        ops.push(op("Tm", vec![n(0.7071), n(0.7071), n(-0.7071), n(0.7071), n(150.0), n(250.0)]));
        ops.push(op("Tj", vec![s("CONFIDENTIAL")]));
        ops.push(op("ET", vec![]));
        ops.push(op("Q", vec![]));
        if !with_all {
            return ops;
        }
        // marked-content artifact watermark
        ops.push(op("BDC", vec![name("Artifact"), Object::Dictionary(dictionary! {"Type" => "Pagination", "Subtype" => "Watermark"})]));
        text(&mut ops, "F1", 30.0, 50.0, 50.0, "DRAFT-ARTIFACT");
        ops.push(op("EMC", vec![]));
        // curve watermark
        ops.push(op("q", vec![]));
        ops.push(op("gs", vec![name("GSlow")]));
        ops.push(op("m", vec![n(1.25), n(1.5)]));
        for k in 0..8 {
            let x = 20.0 + k as f32 * 10.0;
            ops.push(op("c", vec![n(x), n(30.0), n(x + 5.0), n(40.0), n(x + 10.0), n(20.0)]));
        }
        ops.push(op("f", vec![]));
        ops.push(op("Q", vec![]));
        // path watermark
        ops.push(op("q", vec![]));
        ops.push(op("gs", vec![name("GSlow")]));
        ops.push(op("re", vec![n(11.0), n(22.0), n(133.0), n(144.0)]));
        ops.push(op("f", vec![]));
        ops.push(op("Q", vec![]));
        // trace watermark (very low opacity, nothing painted)
        ops.push(op("q", vec![]));
        ops.push(op("gs", vec![name("GSvlow")]));
        ops.push(op("cm", vec![n(1.0), n(0.0), n(0.0), n(1.0), n(7.77), n(8.88)]));
        ops.push(op("Q", vec![]));
        // image watermark (SMask)
        ops.push(op("q", vec![]));
        ops.push(op("cm", vec![n(51.0), n(0.0), n(0.0), n(51.0), n(300.0), n(300.0)]));
        ops.push(op("Do", vec![name("ImWm")]));
        ops.push(op("Q", vec![]));
        // pattern watermark (Form XObject flagged as watermark)
        ops.push(op("q", vec![]));
        ops.push(op("Do", vec![name("FmWm")]));
        ops.push(op("Q", vec![]));
        // ordinary image + ordinary form (must survive auto-detection)
        ops.push(op("q", vec![]));
        ops.push(op("cm", vec![n(52.0), n(0.0), n(0.0), n(52.0), n(400.0), n(400.0)]));
        ops.push(op("Do", vec![name("ImOk")]));
        ops.push(op("Q", vec![]));
        ops.push(op("q", vec![]));
        ops.push(op("Do", vec![name("FmHidden")]));
        ops.push(op("Q", vec![]));
        ops
    };

    let res = |with_x: bool| {
        let mut r = dictionary! {
            "Font" => dictionary! {"F1" => font},
            "ExtGState" => dictionary! {"GSlow" => gs_low, "GSvlow" => gs_vlow},
        };
        if with_x {
            r.set("XObject", dictionary! {"ImOk" => im_ok, "ImWm" => im_wm, "FmWm" => fm_wm, "FmHidden" => fm_hidden});
        }
        r
    };

    // annotations + form widgets for page 1
    let page1_id = b.doc.new_object_id();
    let rect = |a: i64| Object::Array(vec![i(a), i(a), i(a + 50), i(a + 20)]);
    let wm_annot = b.doc.add_object(dictionary! {"Type" => "Annot", "Subtype" => "Watermark", "Rect" => rect(10), "P" => page1_id});
    let stamp = b.doc.add_object(dictionary! {"Type" => "Annot", "Subtype" => "Stamp", "Rect" => rect(80), "Name" => "Draft", "P" => page1_id});
    let note = b.doc.add_object(dictionary! {"Type" => "Annot", "Subtype" => "Text", "Rect" => rect(150),
        "Contents" => Object::string_literal("Reviewer note"), "P" => page1_id});
    let ap = b.doc.add_object(Stream::new(dictionary! {"Type" => "XObject", "Subtype" => "Form",
        "BBox" => vec![i(0), i(0), i(50), i(20)]}, b"0 0 1 rg 0 0 50 20 re f".to_vec()));
    let wm_field = b.doc.add_object(dictionary! {"Type" => "Annot", "Subtype" => "Widget", "FT" => "Tx",
        "T" => Object::string_literal("watermark_field"), "Rect" => rect(220), "P" => page1_id,
        "F" => 4, "AP" => dictionary! {"N" => ap}});
    let name_field = b.doc.add_object(dictionary! {"Type" => "Annot", "Subtype" => "Widget", "FT" => "Tx",
        "T" => Object::string_literal("customer_name"), "V" => Object::string_literal("Ada"), "Rect" => rect(300),
        "P" => page1_id, "F" => 4, "AP" => dictionary! {"N" => ap}});
    let content1 = b.doc.add_object(Stream::new(dictionary! {}, Content { operations: page_ops(true) }.encode().unwrap()));
    b.doc.objects.insert(
        page1_id,
        Object::Dictionary(dictionary! {
            "Type" => "Page", "Parent" => b.pages_id, "Contents" => content1, "Resources" => res(true),
            "MediaBox" => vec![i(0), i(0), i(595), i(842)],
            "Annots" => vec![wm_annot.into(), stamp.into(), note.into(), wm_field.into(), name_field.into()],
        }),
    );
    b.kids.push(page1_id.into());
    b.page(page_ops(false), res(false), dictionary! {});
    b.finish(
        dictionary! {"AcroForm" => dictionary! {"Fields" => vec![wm_field.into(), name_field.into()], "NeedAppearances" => true}},
        None,
    )
}

/// Interactive / sensitive document for `sanitize`: OpenAction JavaScript, page /AA,
/// a URI link, a signature field, an AcroForm text field, Info + XMP metadata and /Perms.
pub fn secure() -> Document {
    let mut b = Builder::new();
    let font = b.font();
    let page_id = b.doc.new_object_id();
    let js = b.doc.add_object(dictionary! {"S" => "JavaScript", "JS" => Object::string_literal("app.alert('hi')")});
    let link = b.doc.add_object(dictionary! {"Type" => "Annot", "Subtype" => "Link", "Rect" => vec![i(10), i(10), i(100), i(30)],
        "A" => dictionary! {"S" => "URI", "URI" => Object::string_literal("https://example.com")}, "P" => page_id});
    let sig_v = b.doc.add_object(dictionary! {"Type" => "Sig", "Filter" => "Adobe.PPKLite", "SubFilter" => "adbe.pkcs7.detached",
        "Contents" => Object::String(vec![0u8; 16], StringFormat::Hexadecimal), "ByteRange" => vec![i(0), i(0), i(0), i(0)]});
    let sig = b.doc.add_object(dictionary! {"Type" => "Annot", "Subtype" => "Widget", "FT" => "Sig", "T" => Object::string_literal("Signature1"),
        "V" => sig_v, "Rect" => vec![i(200), i(10), i(300), i(60)], "P" => page_id, "F" => 4});
    let ap = b.doc.add_object(Stream::new(dictionary! {"Type" => "XObject", "Subtype" => "Form",
        "BBox" => vec![i(0), i(0), i(100), i(20)], "Resources" => dictionary! {"Font" => dictionary! {"F1" => font}}},
        b"BT /F1 10 Tf 2 5 Td (FILLED-VALUE) Tj ET".to_vec()));
    let field = b.doc.add_object(dictionary! {"Type" => "Annot", "Subtype" => "Widget", "FT" => "Tx", "T" => Object::string_literal("name"),
        "V" => Object::string_literal("FILLED-VALUE"), "Rect" => vec![i(320), i(10), i(420), i(30)], "P" => page_id, "F" => 4,
        "AP" => dictionary! {"N" => ap}});
    let mut ops = vec![];
    text(&mut ops, "F1", 14.0, 72.0, 760.0, "Sanitize me");
    let content = b.doc.add_object(Stream::new(dictionary! {}, Content { operations: ops }.encode().unwrap()));
    b.doc.objects.insert(
        page_id,
        Object::Dictionary(dictionary! {
            "Type" => "Page", "Parent" => b.pages_id, "Contents" => content,
            "Resources" => dictionary! {"Font" => dictionary! {"F1" => font}},
            "MediaBox" => vec![i(0), i(0), i(595), i(842)],
            "Annots" => vec![link.into(), sig.into(), field.into()],
            "AA" => dictionary! {"O" => js},
        }),
    );
    b.kids.push(page_id.into());
    let xmp = b.doc.add_object(Stream::new(dictionary! {"Type" => "Metadata", "Subtype" => "XML"}, b"<x:xmpmeta>fixture</x:xmpmeta>".to_vec()));
    b.finish(
        dictionary! {
            "OpenAction" => js,
            "AcroForm" => dictionary! {"Fields" => vec![sig.into(), field.into()], "SigFlags" => 3},
            "Metadata" => xmp,
            "Perms" => dictionary! {"DocMDP" => sig_v},
        },
        Some(dictionary! {"Title" => Object::string_literal("Secret title"), "Author" => Object::string_literal("Someone")}),
    )
}

/// A clean four-page "book": a 26 pt chapter heading, an 18 pt section heading and body text
/// on every page (no watermark), for heading detection / text tests.
pub fn book() -> Document {
    let mut b = Builder::new();
    let font = b.font();
    for p in 1..=4 {
        let mut ops = vec![];
        text(&mut ops, "F1", 26.0, 72.0, 700.0, &format!("Chapter {p} Overview"));
        text(&mut ops, "F1", 18.0, 72.0, 660.0, &format!("{p}.1 Background"));
        text(&mut ops, "F1", 11.0, 72.0, 630.0, &format!("Body text of page {p} goes here."));
        b.page(ops, dictionary! {"Font" => dictionary! {"F1" => font}}, dictionary! {});
    }
    b.finish(dictionary! {}, None)
}

/// A text watermark rotated 90° with an *integer* matrix (`0 1 -1 0 300 100 cm`), as many
/// generators write it; upstream missed it (port fix F1).
pub fn int_rotated() -> Document {
    let mut b = Builder::new();
    let font = b.font();
    let mut ops = vec![];
    text(&mut ops, "F1", 12.0, 72.0, 700.0, "Normal body text");
    ops.push(op("q", vec![]));
    ops.push(op("cm", vec![i(0), i(1), i(-1), i(0), i(300), i(100)]));
    text(&mut ops, "F1", 40.0, 0.0, 0.0, "ROTATED-INT");
    ops.push(op("Q", vec![]));
    b.page(ops, dictionary! {"Font" => dictionary! {"F1" => font}}, dictionary! {});
    b.finish(dictionary! {}, None)
}

/// `basic()` plus a two-level bookmark outline.
pub fn with_outline() -> Document {
    let mut doc = basic();
    let pages: Vec<ObjectId> = doc.get_pages().values().cloned().collect();
    let root_id = doc.trailer.get(b"Root").unwrap().as_reference().unwrap();
    let outlines_id = doc.new_object_id();
    let a = doc.new_object_id();
    let a1 = doc.new_object_id();
    let bm = doc.new_object_id();
    let dest = |p: ObjectId| Object::Array(vec![p.into(), name("Fit")]);
    doc.objects.insert(a1, Object::Dictionary(dictionary! {"Title" => Object::string_literal("Section 1.1"), "Parent" => a, "Dest" => dest(pages[1])}));
    doc.objects.insert(a, Object::Dictionary(dictionary! {"Title" => Object::string_literal("Part One"), "Parent" => outlines_id,
        "Next" => bm, "First" => a1, "Last" => a1, "Count" => 1, "Dest" => dest(pages[0])}));
    doc.objects.insert(bm, Object::Dictionary(dictionary! {"Title" => Object::string_literal("Part Two"), "Parent" => outlines_id,
        "Prev" => a, "Dest" => dest(pages[3])}));
    doc.objects.insert(outlines_id, Object::Dictionary(dictionary! {"Type" => "Outlines", "First" => a, "Last" => bm, "Count" => 3}));
    doc.get_object_mut(root_id).unwrap().as_dict_mut().unwrap().set("Outlines", outlines_id);
    doc
}

/// `basic()` encrypted (RC4-128) with user password [PASSWORD].
pub fn encrypted(path: &Path) {
    let mut doc = basic();
    doc.compress();
    let tmp = path.with_extension("plain.pdf");
    doc.save(&tmp).unwrap();
    let mut doc = Document::load(&tmp).unwrap();
    let _ = std::fs::remove_file(&tmp);
    let version = lopdf::EncryptionVersion::V2 {
        document: &doc,
        owner_password: "owner-pass",
        user_password: PASSWORD,
        key_length: 128,
        permissions: lopdf::Permissions::PRINTABLE,
    };
    let state = lopdf::EncryptionState::try_from(version).unwrap();
    doc.encrypt(&state).unwrap();
    doc.save(path).unwrap();
}

// ---------------------------------------------------------------- auto-clean fixtures --

fn rgb(ops: &mut Vec<Operation>, r: f32, g: f32, b: f32) {
    ops.push(op("rg", vec![n(r), n(g), n(b)]));
}

fn rect_fill(ops: &mut Vec<Operation>, x: f32, y: f32, w: f32, h: f32) {
    ops.push(op("re", vec![n(x), n(y), n(w), n(h)]));
    ops.push(op("f", vec![]));
}

/// Body text lines that differ on every page (so a body can never look "repeated").
pub fn body_lines(p: usize) -> Vec<String> {
    let words = ["cell", "neuron", "membrane", "protein", "enzyme", "tissue", "receptor", "signal", "organ", "nerve", "muscle", "hormone"];
    (0..8).map(|l| format!("Body {p}.{l}: the {} and the {} work together ({})", words[(p * 3 + l) % 12], words[(p * 5 + l * 7) % 12], p * 100 + l)).collect()
}

/// Reproduces the structure of a real InDesign export with an opaque brand footer on pages 2..N:
///   `q /GS0 gs /Fm0 Do Q`  (Form: purple + yellow bars at the bottom, logo image, brand text)
///   `BT … (WWW.EXAMPLE-BRAND.COM) Tj ET`  (white URL text on the bar)
///   `q 0 g /Fm1 Do Q`      (Form: brand name text + two small images)
///   a per-page title at the top, a `/PlacedPDF` marked-content container holding a clipped
///   `q re W n … Q` body region with text and rules, a decorative tab rectangle whose position
///   drifts between pages, and a page number at the bottom right.
/// Page 1 is a cover (full-page image + title) without the footer.
pub fn brand_footer() -> Document {
    let mut b = Builder::new();
    let font = b.font();
    let font2 = b.doc.add_object(dictionary! {"Type" => "Font", "Subtype" => "TrueType", "BaseFont" => "ABCDEF+BrandSans", "Encoding" => "WinAnsiEncoding"});
    let gs0 = b.doc.add_object(dictionary! {"Type" => "ExtGState", "ca" => 1, "CA" => 1, "SMask" => "None"});
    let logo = b.image(false);
    let logo2 = b.image(false);
    let cover = b.image(false);
    let props = b.doc.add_object(dictionary! {"Metadata" => Object::string_literal("placed")});
    let full_bbox = vec![i(0), n(841.89), n(595.276), i(0)];
    let mut f0 = vec![];
    f0.push(op("rg", vec![n(0.474), n(0.197), n(0.534)]));
    rect_fill(&mut f0, 0.0, 5.1, 110.5, 13.5);
    f0.push(op("rg", vec![n(0.986), n(0.824), n(0.048)]));
    rect_fill(&mut f0, 120.0, 5.1, 475.2, 13.5);
    f0.push(op("q", vec![]));
    f0.push(op("cm", vec![n(37.5), n(0.0), n(0.0), n(37.5), n(543.5), n(8.3)]));
    f0.push(op("Do", vec![name("Im0")]));
    f0.push(op("Q", vec![]));
    f0.push(op("BT", vec![]));
    f0.push(op("rg", vec![n(0.539), n(0.316), n(0.628)]));
    f0.push(op("Tf", vec![name("F2"), n(1.0)]));
    f0.push(op("Tm", vec![n(15.0), n(0.0), n(0.0), n(15.0), n(491.8), n(24.7)]));
    f0.push(op("Tj", vec![s("BrandLogo")]));
    f0.push(op("ET", vec![]));
    let fm0 = b.doc.add_object(Stream::new(
        dictionary! {"Type" => "XObject", "Subtype" => "Form", "BBox" => full_bbox.clone(), "Matrix" => vec![i(1), i(0), i(0), i(1), i(0), i(0)],
            "Resources" => dictionary! {"Font" => dictionary! {"F2" => font2}, "ExtGState" => dictionary! {"GS0" => gs0}, "XObject" => dictionary! {"Im0" => logo}}},
        Content { operations: f0 }.encode().unwrap(),
    ));
    let mut f1 = vec![];
    f1.push(op("BT", vec![]));
    f1.push(op("rg", vec![n(1.0), n(1.0), n(1.0)]));
    f1.push(op("Tf", vec![name("F2"), n(1.0)]));
    f1.push(op("Tm", vec![n(12.0), n(0.0), n(0.0), n(12.0), n(338.0), n(7.6)]));
    f1.push(op("Tj", vec![s("EXAMPLEBRAND")]));
    f1.push(op("ET", vec![]));
    for (k, (x, y)) in [(311.8, 6.6), (324.4, 6.9)].iter().enumerate() {
        f1.push(op("q", vec![]));
        f1.push(op("cm", vec![n(10.5), n(0.0), n(0.0), n(10.5), n(*x), n(*y)]));
        f1.push(op("Do", vec![name(if k == 0 { "Im0" } else { "Im1" })]));
        f1.push(op("Q", vec![]));
    }
    let fm1 = b.doc.add_object(Stream::new(
        dictionary! {"Type" => "XObject", "Subtype" => "Form", "BBox" => full_bbox, "Matrix" => vec![i(1), i(0), i(0), i(1), i(0), i(0)],
            "Resources" => dictionary! {"Font" => dictionary! {"F2" => font2}, "XObject" => dictionary! {"Im0" => logo, "Im1" => logo2}}},
        Content { operations: f1 }.encode().unwrap(),
    ));
    let res = dictionary! {
        "Font" => dictionary! {"F1" => font, "TT0" => font2},
        "ExtGState" => dictionary! {"GS0" => gs0},
        "XObject" => dictionary! {"Fm0" => fm0, "Fm1" => fm1, "ImC" => cover},
        "Properties" => dictionary! {"MC0" => props},
    };
    // cover
    let mut ops = vec![];
    ops.push(op("q", vec![]));
    ops.push(op("cm", vec![n(595.0), n(0.0), n(0.0), n(842.0), n(0.0), n(0.0)]));
    ops.push(op("Do", vec![name("ImC")]));
    ops.push(op("Q", vec![]));
    text(&mut ops, "F1", 39.0, 55.0, 640.0, "Concept maps - Biology 11");
    b.page(ops, res.clone(), dictionary! {});
    let titles = ["Chapter 1: Nervous system", "Chapter 2: Senses", "Chapter 3: Movement", "Chapter 4: Hormones", "Chapter 5: Immunity", "Chapter 6: Cell division", "Chapter 7: Reproduction"];
    for p in 2..=8usize {
        let mut ops = vec![];
        ops.push(op("q", vec![]));
        ops.push(op("gs", vec![name("GS0")]));
        ops.push(op("Do", vec![name("Fm0")]));
        ops.push(op("Q", vec![]));
        ops.push(op("BT", vec![]));
        ops.push(op("rg", vec![n(1.0), n(1.0), n(1.0)]));
        ops.push(op("gs", vec![name("GS0")]));
        ops.push(op("Tf", vec![name("TT0"), n(1.0)]));
        ops.push(op("Tm", vec![n(12.0), n(0.0), n(0.0), n(12.0), n(123.3), n(7.8)]));
        ops.push(op("Tj", vec![s("WWW.EXAMPLE-BRAND.COM")]));
        ops.push(op("ET", vec![]));
        ops.push(op("q", vec![]));
        ops.push(op("g", vec![n(0.0)]));
        ops.push(op("Do", vec![name("Fm1")]));
        ops.push(op("Q", vec![]));
        // per-page title (top band, varies per page → must stay)
        ops.push(op("BT", vec![]));
        ops.push(op("rg", vec![n(0.474), n(0.197), n(0.534)]));
        ops.push(op("Tf", vec![name("F1"), n(1.0)]));
        ops.push(op("Tm", vec![n(24.0), n(0.0), n(0.0), n(24.0), n(150.0 + p as f32 * 7.0), n(766.8)]));
        ops.push(op("Tj", vec![s(titles[p - 2])]));
        ops.push(op("ET", vec![]));
        // body: PlacedPDF container with a clipped region
        ops.push(op("BDC", vec![name("PlacedPDF"), name("MC0")]));
        ops.push(op("q", vec![]));
        ops.push(op("re", vec![i(0), n(43.1), n(595.3), n(693.9)]));
        ops.push(op("W", vec![]));
        ops.push(op("n", vec![]));
        for (l, line) in body_lines(p).iter().enumerate() {
            text(&mut ops, "F1", 11.0, 72.0, 680.0 - l as f32 * 22.0, line);
        }
        ops.push(op("RG", vec![n(0.58), n(0.59), n(0.6)]));
        for l in 0..6 {
            ops.push(op("q", vec![]));
            ops.push(op("cm", vec![n(1.0), n(0.0), n(0.0), n(1.0), n(460.0), n(500.0 - l as f32 * 30.0)]));
            ops.push(op("m", vec![i(0), i(0)]));
            ops.push(op("l", vec![i(0), n(20.0)]));
            ops.push(op("S", vec![]));
            ops.push(op("Q", vec![]));
        }
        ops.push(op("Q", vec![]));
        ops.push(op("EMC", vec![]));
        // page number (bottom right) — only removed with --include-page-numbers
        text(&mut ops, "F1", 10.0, 560.0, 30.0, &format!("{}", p + 40));
        // decorative tab whose position drifts from page to page (body decoration → must stay)
        rgb(&mut ops, 0.474, 0.197, 0.534);
        rect_fill(&mut ops, 470.5, 640.0 + (p as f32 * 9.0) % 60.0, 124.8, 22.2);
        b.page(ops, res.clone(), dictionary! {});
    }
    b.finish(dictionary! {}, Some(dictionary! {"Producer" => Object::string_literal("Adobe PDF Library (fixture)")}))
}

/// Four pages: a company logo image at the top left of every page and a semi-transparent
/// diagonal "CONFIDENTIAL" text watermark on every page; body text differs per page.
pub fn repeated_logo() -> Document {
    let mut b = Builder::new();
    let font = b.font();
    let gs = b.gs(0.25);
    let logo = b.image(false);
    let res = dictionary! {"Font" => dictionary! {"F1" => font}, "ExtGState" => dictionary! {"GSw" => gs}, "XObject" => dictionary! {"Logo" => logo}};
    for p in 1..=4usize {
        let mut ops = vec![];
        ops.push(op("q", vec![]));
        ops.push(op("cm", vec![n(60.0), n(0.0), n(0.0), n(24.0), n(36.0), n(800.0)]));
        ops.push(op("Do", vec![name("Logo")]));
        ops.push(op("Q", vec![]));
        for (l, line) in body_lines(p).iter().enumerate() {
            text(&mut ops, "F1", 12.0, 72.0, 720.0 - l as f32 * 20.0, line);
        }
        ops.push(op("q", vec![]));
        ops.push(op("gs", vec![name("GSw")]));
        ops.push(op("BT", vec![]));
        ops.push(op("Tf", vec![name("F1"), n(64.0)]));
        ops.push(op("Tm", vec![n(0.7071), n(0.7071), n(-0.7071), n(0.7071), n(140.0), n(230.0)]));
        ops.push(op("Tj", vec![s("CONFIDENTIAL")]));
        ops.push(op("ET", vec![]));
        ops.push(op("Q", vec![]));
        b.page(ops, res.clone(), dictionary! {});
    }
    b.finish(dictionary! {}, None)
}

/// One page of body text with single-page marks: an `/Artifact /Watermark` section, a Stamp
/// annotation, a semi-transparent diagonal "SAMPLE" text, and a normal note annotation (kept).
pub fn single_marks() -> Document {
    let mut b = Builder::new();
    let font = b.font();
    let gs = b.gs(0.3);
    let res = dictionary! {"Font" => dictionary! {"F1" => font}, "ExtGState" => dictionary! {"GSw" => gs}};
    let mut ops = vec![];
    for (l, line) in body_lines(1).iter().enumerate() {
        text(&mut ops, "F1", 12.0, 72.0, 720.0 - l as f32 * 20.0, line);
    }
    let mut ad = Dictionary::new();
    ad.set("Type", "Pagination");
    ad.set("Subtype", "Watermark");
    ops.push(op("BDC", vec![name("Artifact"), Object::Dictionary(ad)]));
    text(&mut ops, "F1", 30.0, 200.0, 400.0, "DRAFT-ARTIFACT");
    ops.push(op("EMC", vec![]));
    ops.push(op("q", vec![]));
    ops.push(op("gs", vec![name("GSw")]));
    ops.push(op("BT", vec![]));
    ops.push(op("Tf", vec![name("F1"), n(72.0)]));
    ops.push(op("Tm", vec![n(0.7071), n(0.7071), n(-0.7071), n(0.7071), n(160.0), n(200.0)]));
    ops.push(op("Tj", vec![s("SAMPLE")]));
    ops.push(op("ET", vec![]));
    ops.push(op("Q", vec![]));
    let stamp = b.doc.add_object(dictionary! {"Type" => "Annot", "Subtype" => "Stamp", "Rect" => vec![i(400), i(700), i(560), i(760)], "Name" => "Approved", "Contents" => Object::string_literal("APPROVED STAMP")});
    let note = b.doc.add_object(dictionary! {"Type" => "Annot", "Subtype" => "Text", "Rect" => vec![i(20), i(20), i(40), i(40)], "Contents" => Object::string_literal("Reviewer note")});
    b.page(ops, res, dictionary! {"Annots" => vec![Object::Reference(stamp), Object::Reference(note)]});
    b.finish(dictionary! {}, None)
}

/// Control: three pages of ordinary text (different on each page), no watermark of any kind.
pub fn control() -> Document {
    let mut b = Builder::new();
    let font = b.font();
    let res = dictionary! {"Font" => dictionary! {"F1" => font}};
    for p in 1..=3usize {
        let mut ops = vec![];
        text(&mut ops, "F1", 20.0, 72.0, 700.0, &format!("Section {p}: {}", ["Introduction", "Methods", "Results"][p - 1]));
        for (l, line) in body_lines(p).iter().enumerate() {
            text(&mut ops, "F1", 12.0, 72.0, 660.0 - l as f32 * 20.0, line);
        }
        ops.push(op("RG", vec![n(0.0), n(0.0), n(0.0)]));
        ops.push(op("m", vec![n(72.0), n(640.0 - p as f32 * 5.0)]));
        ops.push(op("l", vec![n(500.0), n(640.0 - p as f32 * 5.0)]));
        ops.push(op("S", vec![]));
        b.page(ops, res.clone(), dictionary! {});
    }
    b.finish(dictionary! {}, None)
}

/// Six pages whose body differs per page, with a running title in the top band that changes per
/// chapter and a page number at the bottom centre. Nothing here may be removed by default;
/// with --include-page-numbers only the page numbers go.
pub fn body_varying() -> Document {
    let mut b = Builder::new();
    let font = b.font();
    let res = dictionary! {"Font" => dictionary! {"F1" => font}};
    for p in 1..=6usize {
        let mut ops = vec![];
        text(&mut ops, "F1", 14.0, 200.0, 800.0, &format!("Part {} - {}", (p + 1) / 2, ["Origins", "Growth", "Decline"][(p - 1) / 2]));
        for (l, line) in body_lines(p + 10).iter().enumerate() {
            text(&mut ops, "F1", 12.0, 72.0, 700.0 - l as f32 * 20.0, line);
        }
        text(&mut ops, "F1", 10.0, 290.0, 30.0, &format!("{p}"));
        b.page(ops, res.clone(), dictionary! {});
    }
    b.finish(dictionary! {}, None)
}

// ---------------------------------------------------------------- Persian (RTL) fixture --

/// The Persian sample lines, as a scanned-and-OCR'd PDF stores them: glyphs in *visual*
/// (left-to-right painting) order, a 1 pt font scaled ×11 by the text matrix, Type0/Identity-H
/// fonts with a ToUnicode map. Each entry: (font, y, fragments as (x, visual text)); fragments
/// are listed in the order they are painted (not left to right).
pub const PERSIAN_LINES: &[(&str, f32, &[(f32, &str)])] = &[
    // "نقشه مفهومی و نمودار درختی", painted right part first, as two fragments
    ("C2_0", 643.9, &[(127.2, "و یموهفم هشقن"), (55.2, "یتخرد رادومن ")]),
    // "زیست یازدهم"
    ("C2_0", 561.9, &[(152.4, "مهدزای تسیز")]),
    // "آسه (اکسون)" with the ToUnicode map giving the logical bracket for each glyph
    ("C2_2", 434.8, &[(372.7, ")نوسکا( هسآ")]),
    // "ناقل عصبی: دوپامین 50" — the number painted separately, left of the words
    ("C2_0", 466.1, &[(110.7, "نیماپود :یبصع لقان"), (90.0, "50")]),
    // Latin text stays as it is
    ("C2_0", 300.0, &[(72.0, "PDF Knife 0.3.1")]),
];

/// Codes the ToUnicode map of /C2_3 does not cover (like the sample's "????م ???? ی??? ???").
pub const PERSIAN_UNMAPPED_LINE: (f32, f32) = (101.0, 485.2);

pub fn persian() -> Document {
    let mut b = Builder::new();
    // one code per distinct character (2-byte CIDs)
    let mut chars: Vec<char> = PERSIAN_LINES.iter().flat_map(|l| l.2.iter().flat_map(|f| f.1.chars())).collect();
    chars.extend("مهی".chars());
    chars.sort();
    chars.dedup();
    let code = |c: char| -> u16 { 1 + chars.iter().position(|x| *x == c).unwrap() as u16 };
    let mut bfchar = String::new();
    for c in &chars {
        let mut u = [0u16; 2];
        let hex: String = c.encode_utf16(&mut u).iter().map(|x| format!("{x:04X}")).collect();
        bfchar.push_str(&format!("<{:04X}> <{}>\n", code(*c), hex));
    }
    let cmap = format!(
        "/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n/CMapName /Adobe-Identity-UCS def\n/CMapType 2 def\n1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n{} beginbfchar\n{}endbfchar\nendcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n",
        chars.len(),
        bfchar
    );
    let tounicode = b.doc.add_object(Stream::new(dictionary! {}, cmap.into_bytes()));
    let mut type0 = |name: &str, to_unicode: bool| -> ObjectId {
        let cid = b.doc.add_object(dictionary! {
            "Type" => "Font", "Subtype" => "CIDFontType2", "BaseFont" => name,
            "CIDSystemInfo" => dictionary! {"Registry" => s("Adobe"), "Ordering" => s("Identity"), "Supplement" => 0},
            "DW" => 500, "CIDToGIDMap" => "Identity",
        });
        let mut d = dictionary! {
            "Type" => "Font", "Subtype" => "Type0", "BaseFont" => name, "Encoding" => "Identity-H",
            "DescendantFonts" => vec![cid.into()],
        };
        if to_unicode {
            d.set("ToUnicode", tounicode);
        }
        b.doc.add_object(d)
    };
    let c0 = type0("PersianOCR-Regular", true);
    let c2 = type0("PersianOCR-Bold", true);
    let c3 = type0("PersianOCR-Symbols", true);
    let hex = |t: &str| -> Object {
        Object::String(t.chars().flat_map(|c| code(c).to_be_bytes()).collect(), StringFormat::Hexadecimal)
    };
    let mut ops = vec![];
    for (font, y, frags) in PERSIAN_LINES {
        for (x, t) in frags.iter() {
            ops.push(op("BT", vec![]));
            ops.push(op("Tf", vec![name(font), i(1)]));
            ops.push(op("Tm", vec![i(11), i(0), i(0), i(11), n(*x), n(*y)]));
            ops.push(op("Tj", vec![hex(t)]));
            ops.push(op("ET", vec![]));
        }
    }
    // a run whose codes are missing from the ToUnicode map (0x0F00+), with one mapped "م"
    let (ux, uy) = PERSIAN_UNMAPPED_LINE;
    let mut bytes: Vec<u8> = vec![];
    for k in 0..4u16 {
        bytes.extend((0x0F00 + k).to_be_bytes());
    }
    bytes.extend(code('م').to_be_bytes());
    ops.push(op("BT", vec![]));
    ops.push(op("Tf", vec![name("C2_3"), i(1)]));
    ops.push(op("Tm", vec![i(11), i(0), i(0), i(11), n(ux), n(uy)]));
    ops.push(op("Tj", vec![Object::String(bytes, StringFormat::Hexadecimal)]));
    ops.push(op("ET", vec![]));
    let res = dictionary! {"Font" => dictionary! {"C2_0" => c0, "C2_2" => c2, "C2_3" => c3}};
    b.page(ops, res, dictionary! {});
    b.finish(dictionary! {}, None)
}

pub const STREAM_TXT: &str = "BT\n/F1 18 Tf\n\n72 700 Td\n(IMPORTED STREAM) Tj\n\nET\n";

/// Write every fixture into `dir`; returns the paths by name.
pub fn write_all(dir: &Path) -> std::collections::BTreeMap<&'static str, PathBuf> {
    std::fs::create_dir_all(dir).unwrap();
    let mut m = std::collections::BTreeMap::new();
    // Streams are Flate-compressed like in almost every real PDF; `raw` keeps them uncompressed.
    let mut put = |k: &'static str, mut d: Document| {
        let p = dir.join(format!("{k}.pdf"));
        if k != "raw" {
            d.compress();
        }
        d.save(&p).unwrap();
        m.insert(k, p);
    };
    put("basic", basic());
    put("raw", basic());
    put("book", book());
    put("introt", int_rotated());
    put("watermarks", watermarks());
    put("secure", secure());
    put("outline", with_outline());
    put("brandbar", brand_footer());
    put("logos", repeated_logo());
    put("marks", single_marks());
    put("control", control());
    put("varying", body_varying());
    put("persian", persian());
    let enc = dir.join("encrypted.pdf");
    encrypted(&enc);
    m.insert("encrypted", enc);
    let st = dir.join("stream.txt");
    std::fs::write(&st, STREAM_TXT).unwrap();
    m.insert("stream", st);
    m
}

// ------------------------------------------------------------------ i18n (0.3.2) ---

/// Which language must not show up in a run's output.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Leak {
    /// Persian output (the default) that still contains English message text.
    EnglishInPersian,
    /// `--lang en` output that contains Persian message text.
    PersianInEnglish,
}

fn catalog() -> &'static Vec<(String, String)> {
    static CAT: std::sync::OnceLock<Vec<(String, String)>> = std::sync::OnceLock::new();
    CAT.get_or_init(|| {
        let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../core/i18n/fa.json");
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
        v["strings"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.as_str().unwrap().to_string())).collect()
    })
}

/// The literal pieces of a catalog text (placeholders removed), trimmed.
fn fragments(s: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    let mut depth = 0;
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                cur.push('{');
            }
            '}' if depth == 0 && chars.peek() == Some(&'}') => {
                chars.next();
                cur.push('}');
            }
            '{' => {
                depth += 1;
                out.push(std::mem::take(&mut cur));
            }
            '}' if depth > 0 => depth -= 1,
            _ if depth > 0 => {}
            '\n' => out.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
    }
    out.push(cur);
    out.into_iter().map(|f| f.trim().to_string()).filter(|f| !f.is_empty()).collect()
}

fn english_words(s: &str) -> usize {
    s.split(|c: char| !c.is_ascii_alphabetic()).filter(|w| w.len() >= 3).count()
}

fn is_persian(c: char) -> bool {
    ('\u{0600}'..='\u{06FF}').contains(&c)
}

/// A message fragment of the other language found in `text`, if any.
pub fn i18n_leak(text: &str, which: Leak) -> Option<String> {
    let all_fa: String = catalog().iter().map(|(_, f)| f.as_str()).collect::<Vec<_>>().join("\n");
    for (en, fa) in catalog() {
        match which {
            Leak::EnglishInPersian => {
                for f in fragments(en) {
                    if f.len() >= 10 && english_words(&f) >= 2 && !all_fa.contains(&f) && text.contains(&f) {
                        return Some(f);
                    }
                }
            }
            Leak::PersianInEnglish => {
                for f in fragments(fa) {
                    if f.chars().filter(|&c| is_persian(c)).count() >= 6 && text.contains(&f) {
                        return Some(f);
                    }
                }
            }
        }
    }
    None
}
