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
    let enc = dir.join("encrypted.pdf");
    encrypted(&enc);
    m.insert("encrypted", enc);
    let st = dir.join("stream.txt");
    std::fs::write(&st, STREAM_TXT).unwrap();
    m.insert("stream", st);
    m
}
