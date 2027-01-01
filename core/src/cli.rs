//! Command-line definition and dispatcher of pdf-knife.
//!
//! Moved verbatim from the original `src/main.rs` (zeromoul/pdf-knife, MIT © 2026 molin)
//! so that it can be reused as a library by the Android JNI bridge. Only visibility
//! (`pub`) and the entry points (`execute`, `run_from_args`) were added.

use crate::cmd;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "pdf-knife", author = "molin", version = "0.1.0",about = "PDF content stream and resource analysis / editing tool", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Password to open the document (for encrypted PDFs)
    #[arg(long, global = true)]
    pub password: Option<String>,

    /// Output language: fa = Persian (default), en = English (also env PDFKNIFE_LANG)
    #[arg(long, global = true, value_parser = ["fa", "en"])]
    pub lang: Option<String>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Extract the content stream (Contents) of a page to a file
    Extract {
        /// Input PDF file path
        input: PathBuf,
        /// Page number (from 1)
        #[arg(short, long, default_value_t = 1)]
        page: u32,
        /// Page range, e.g. "1,3,5-8" (mutually exclusive with --all-pages)
        #[arg(long)]
        pages: Option<String>,
        /// Process all pages
        #[arg(long)]
        all_pages: bool,
        /// Output file path (default name used when omitted)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Replace a page's content with a content stream imported from a text file
    Import {
        /// Input PDF file path
        input_pdf: PathBuf,
        /// Output PDF file path
        output_pdf: PathBuf,
        /// Page number (from 1)
        #[arg(short, long, default_value_t = 1)]
        page: u32,
        /// Content stream text file path
        #[arg(short, long)]
        stream_file: PathBuf,
        /// Strip redundant whitespace before importing
        #[arg(long)]
        strip_whitespace: bool,
    },
    /// List the resource objects of a page
    ListRes {
        /// Input PDF file path
        input: PathBuf,
        /// Page number (from 1)
        #[arg(short, long, default_value_t = 1)]
        page: u32,
        /// Page range, e.g. "1,3,5-8" (mutually exclusive with --all-pages)
        #[arg(long)]
        pages: Option<String>,
        /// Process all pages
        #[arg(long)]
        all_pages: bool,
        /// Keyword filter on resource name or type
        #[arg(long)]
        query: Option<String>,
        /// Exact resource name (e.g. Im0, F1)
        #[arg(long)]
        name: Option<String>,
        /// Also show a summary of the resource stream content
        #[arg(long)]
        show_stream: bool,
    },
    /// Show page text with its position (X, Y coordinates), in logical reading order (right-to-left aware)
    TextInfo {
        /// Input PDF file path
        input: PathBuf,
        /// Page number (from 1)
        #[arg(short, long, default_value_t = 1)]
        page: u32,
        /// Process all pages
        #[arg(long)]
        all_pages: bool,
    },
    /// List / filter page operators
    ListOps {
        /// Input PDF file path
        input: PathBuf,
        /// Page number (from 1)
        #[arg(short, long, default_value_t = 1)]
        page: u32,
        /// Filter by operator category (e.g. textshow/path/color)
        #[arg(short, long)]
        category: Option<String>,
        /// Filter by operator (several allowed, e.g. --op Tj TJ)
        #[arg(long, num_args = 0..)]
        op: Vec<String>,
        /// Print per-operator statistics
        #[arg(long)]
        stats: bool,
        /// Print each operator's byte offset in the stream
        #[arg(long)]
        offsets: bool,
        /// Parse the operators inside a Form XObject (resource name, e.g. Fm0)
        #[arg(long)]
        xobject: Option<String>,
        /// Process all pages
        #[arg(long)]
        all_pages: bool,
    },
    /// Delete page operators by index
    DeleteOps {
        /// Input PDF file path
        input: PathBuf,
        /// Output PDF file path
        output: PathBuf,
        /// Page number (from 1)
        #[arg(short, long, default_value_t = 1)]
        page: u32,
        /// Range to delete (first and last index), e.g. --range 10 20
        #[arg(long, num_args = 2)]
        range: Vec<usize>,
        /// Operator indices to skip (several allowed)
        #[arg(long, num_args = 0..)]
        skip: Vec<usize>,
    },
    /// Search and replace a string in the content stream
    Replace {
        /// Input PDF file path
        input: PathBuf,
        /// Output PDF file path
        output: PathBuf,
        /// Page number (from 1)
        #[arg(short, long, default_value_t = 1)]
        page: u32,
        /// Old string (required)
        #[arg(long)]
        old: String,
        /// New string (default empty = delete)
        #[arg(long, default_value = "")]
        new: String,
        /// Use regular-expression replacement
        #[arg(short, long)]
        regex: bool,
    },
    /// Show image details
    ListImages {
        /// Input PDF file path
        input: PathBuf,
        /// Page number (from 1)
        #[arg(short, long, default_value_t = 1)]
        page: u32,
        /// Page range, e.g. "1,3,5-8" (mutually exclusive with --all-pages)
        #[arg(long)]
        pages: Option<String>,
        /// Process all pages
        #[arg(long)]
        all_pages: bool,
    },

    /// Extract an image resource
    ExtractImage {
        /// Input PDF file path
        input: PathBuf,
        /// Page number (from 1)
        #[arg(short, long, default_value_t = 1)]
        page: u32,
        /// Resource name (e.g. Im0)
        #[arg(long)]
        res_name: String,
        /// Output image file path
        #[arg(short, long)]
        output: PathBuf,
    },
    /// Print a hex byte view of the content stream
    HexView {
        /// Input PDF file path
        input: PathBuf,
        /// Page number (from 1)
        #[arg(short, long, default_value_t = 1)]
        page: u32,
        /// Page range, e.g. "1,3,5-8" (mutually exclusive with --all-pages)
        #[arg(long)]
        pages: Option<String>,
        /// Process all pages
        #[arg(long)]
        all_pages: bool,
    },
    /// List all annotations
    ListAnnots {
        /// Input PDF file path
        input: PathBuf,
        /// Page number (from 1)
        #[arg(short, long, default_value_t = 1)]
        page: u32,
        /// Page range, e.g. "1,3,5-8" (mutually exclusive with --all-pages)
        #[arg(long)]
        pages: Option<String>,
        /// Process all pages
        #[arg(long)]
        all_pages: bool,
    },
    /// Deep inspection of a page: combined report of text, positions, annotations and resource problems
    Inspect {
        /// Input PDF file path
        input: PathBuf,
        /// Page number (from 1)
        #[arg(short, long, default_value_t = 1)]
        page: u32,
        /// Page range, e.g. "1,3,5-8" (mutually exclusive with --all-pages)
        #[arg(long)]
        pages: Option<String>,
        /// Process all pages
        #[arg(long)]
        all_pages: bool,
        /// Enable the annotation check
        #[arg(long)]
        annots: bool,
        /// Enable the resource check
        #[arg(long)]
        resources: bool,
        /// Print raw debug information
        #[arg(long)]
        raw: bool,
        /// Enable the text check
        #[arg(long)]
        text: bool,
    },
    /// Remove a resource
    DelRes {
        /// Input PDF file path
        input: PathBuf,
        /// Output PDF file path
        output: PathBuf,
        /// Page number (from 1)
        #[arg(short, long, default_value_t = 1)]
        page: u32,
        /// Resource type (e.g. Font / XObject / ExtGState)
        #[arg(long)]
        res_type: String,
        /// Resource name (e.g. F1 / Im0)
        #[arg(long)]
        res_name: String,
    },
    /// Show the raw content of any object (object tree browser)
    Obj {
        /// Input PDF file path
        input: PathBuf,
        /// Object ID
        #[arg(long)]
        id: Option<u32>,
        /// Print the trailer dictionary
        #[arg(long)]
        trailer: bool,
        /// Print the catalog object
        #[arg(long)]
        catalog: bool,
        /// Also show the object's stream content
        #[arg(long)]
        stream: bool,
    },
    /// Show font encoding / ToUnicode information
    FontInfo {
        /// Input PDF file path
        input: PathBuf,
        /// Page number (from 1)
        #[arg(short, long, default_value_t = 1)]
        page: u32,
        /// Page range, e.g. "1,3,5-8" (mutually exclusive with --all-pages)
        #[arg(long)]
        pages: Option<String>,
        /// Process all pages
        #[arg(long)]
        all_pages: bool,
        /// Font resource name (e.g. F1)
        #[arg(long)]
        name: Option<String>,
        /// Show a summary of the ToUnicode CMap
        #[arg(long)]
        cmap: bool,
        /// Show the Widths table
        #[arg(long)]
        widths: bool,
    },
    /// Show all page boxes and the rotation
    PageInfo {
        /// Input PDF file path
        input: PathBuf,
        /// Page number (from 1)
        #[arg(short, long, default_value_t = 1)]
        page: u32,
        /// Set a page box (MediaBox/CropBox/BleedBox/TrimBox/ArtBox)
        #[arg(long)]
        set_box: Option<String>,
        /// Box coordinates: llx lly urx ury (4 numbers)
        #[arg(long, num_args = 4, allow_hyphen_values = true)]
        rect: Vec<f32>,
        /// Output PDF file path (required when modifying)
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Show rotation information
        #[arg(long)]
        rotate: bool,
        /// Set the rotation angle (0/90/180/270)
        #[arg(long)]
        set_rotate: Option<i64>,
    },
    /// Show / navigate the bookmark outline
    Outline {
        /// Input PDF file path
        input: PathBuf,
        /// Maximum depth to expand (all when omitted)
        #[arg(long)]
        depth: Option<usize>,
    },
    /// Generate bookmarks for a PDF without an outline (default: one bookmark per page)
    AutoOutline {
        /// Input PDF file path
        input: PathBuf,
        /// Output PDF file path
        output: PathBuf,
        /// Bookmark title prefix (default by output language: "صفحه" / "Page" → "<prefix> 1")
        #[arg(long)]
        title_prefix: Option<String>,
        /// Detect the large headings on each page and use them as bookmark titles
        #[arg(long)]
        detect_headings: bool,
        /// Try to build a hierarchical outline from chapter/section numbers
        #[arg(long)]
        hierarchical: bool,
        /// Only preview the detected headings and levels; do not write the output PDF
        #[arg(long)]
        preview_headings: bool,
        /// Minimum font size for heading detection
        #[arg(long, default_value_t = 16.0)]
        min_font_size: f32,
        /// Maximum heading candidates used per page
        #[arg(long, default_value_t = 1)]
        max_per_page: usize,
        /// Custom regex for level-1 headings
        #[arg(long)]
        chapter_pattern: Option<String>,
        /// Custom regex for level-2 headings
        #[arg(long)]
        section_pattern: Option<String>,
        /// Custom regex for level-3 headings
        #[arg(long)]
        subsection_pattern: Option<String>,
        /// Fall back to one bookmark per page when heading detection fails
        #[arg(long)]
        fallback_to_pages: bool,
        /// Overwrite the Catalog/Outlines reference even if an outline exists
        #[arg(long)]
        force: bool,
    },
    /// Page operations (delete / rotate / keep a subset / reorder)
    PageOp {
        /// Input PDF file path
        input: PathBuf,
        /// Output PDF file path
        output: PathBuf,
        /// Page numbers to delete (several allowed)
        #[arg(long, num_args = 0..)]
        delete: Vec<u32>,
        /// Rotation rule (format: page:angle, e.g. 1:90)
        #[arg(long, num_args = 0..)]
        rotate: Vec<String>,
        /// Keep only these pages (several allowed)
        #[arg(long, num_args = 0..)]
        keep: Vec<u32>,
        /// Reorder pages: list the page numbers in the new order (e.g. --reorder 3 1 2)
        #[arg(long, num_args = 0..)]
        reorder: Vec<u32>,
    },
    /// Show basic document information (version / encryption / metadata / permissions)
    DocInfo {
        /// Input PDF file path
        input: PathBuf,
    },
    /// Print a tree-style structure report of pages (text / images / annotations / forms / watermark hints)
    Analyze {
        /// Input PDF file path
        input: PathBuf,
        /// Page number (from 1, default page 1)
        #[arg(short, long, default_value_t = 1)]
        page: u32,
        /// Page range, e.g. "1,3,5-8"
        #[arg(long)]
        pages: Option<String>,
        /// Analyze all pages
        #[arg(long)]
        all_pages: bool,
    },
    /// Merge several PDFs into one
    #[command(
        after_long_help = "Examples:\n  1) Merge all pages\n     pdf-knife merge a.pdf b.pdf -o out.pdf\n\n  2) The same page range from every input file\n     pdf-knife merge a.pdf b.pdf --pages 1,3,5-8 -o out.pdf\n\n  3) A page range per input file (count must match the input files)\n     pdf-knife merge a.pdf b.pdf c.pdf --pages 1-2 3 5-7 -o out.pdf"
    )]
    Merge {
        /// Input files (merged in this order)
        #[arg(num_args = 1..)]
        inputs: Vec<PathBuf>,
        /// Page ranges to merge (e.g. "1,3,5-8")
        ///
        /// Rules:
        /// 1) omitted: all pages of every input file
        /// 2) one value: the same range for every input file
        /// 3) N values: N must equal the number of input files, matched in order
        #[arg(long, num_args = 1.., verbatim_doc_comment)]
        pages: Vec<String>,
        /// Output PDF file path
        #[arg(short, long)]
        output: PathBuf,
    },
    /// Set a dictionary key of any object directly
    SetObj {
        /// Input PDF file path
        input: PathBuf,
        /// Output PDF file path
        output: PathBuf,
        /// Object ID number
        #[arg(long)]
        id: u32,
        /// Key name to set (without /)
        #[arg(long)]
        key: String,
        /// New value (integer / real / boolean true|false / name /Name / string "..." / null / delete to remove)
        #[arg(long)]
        value: String,
    },
    /// Change the operands of the operator with the given index in a content stream (text / color / position …)
    ///
    /// Operand format: numbers as 0.5 / names with a slash /F1 / text as Hello
    /// Example (color): patch-op -p 1 --index 42 --operator rg --operands 1.0 0 0 -i a.pdf -o b.pdf
    /// Example (position): patch-op -p 1 --index 10 --operator Td --operands 100 200 -i a.pdf -o b.pdf
    #[command(
        after_long_help = "Operand rules:\n  number  → write it as is: 1  0.5  -10\n  name    → /F1  /DeviceRGB\n  text    → Hello (without parentheses)\n  boolean → true / false\n  null    → null"
    )]
    PatchOp {
        /// Input PDF file path
        #[arg(short, long)]
        input: PathBuf,
        /// Output PDF file path
        #[arg(short, long)]
        output: PathBuf,
        /// Page number (from 1); --obj-id takes precedence
        #[arg(short, long, default_value_t = 1)]
        page: u32,
        /// Object ID to edit directly (resource stream / Form XObject …); takes precedence over --page
        #[arg(long)]
        obj_id: Option<u32>,
        /// Operator index (first column of list-ops, from 0)
        #[arg(long)]
        index: usize,
        /// Expected operator name (error if it does not match, a safety check, e.g. rg / Td / Tj)
        #[arg(long)]
        operator: Option<String>,
        /// New operands (in order)
        #[arg(long, num_args = 0..)]
        operands: Vec<String>,
        /// Form XObject resource name (e.g. Fm0) instead of the page content stream
        #[arg(long)]
        xobject: Option<String>,
    },
    /// Insert a new operator at a position in a content stream
    InsertOp {
        /// Input PDF file path
        #[arg(short, long)]
        input: PathBuf,
        /// Output PDF file path
        #[arg(short, long)]
        output: PathBuf,
        /// Page number (from 1)
        #[arg(short, long, default_value_t = 1)]
        page: u32,
        /// Object ID to edit directly (resource stream …); takes precedence over --page
        #[arg(long)]
        obj_id: Option<u32>,
        /// Insert position (inserted before this index; 0 = at the start; out of range = appended)
        #[arg(long)]
        index: usize,
        /// Operator name (e.g. rg / Td / Tj / cm)
        #[arg(long)]
        operator: String,
        /// Operands
        #[arg(long, num_args = 0..)]
        operands: Vec<String>,
        /// Form XObject resource name (e.g. Fm0)
        #[arg(long)]
        xobject: Option<String>,
    },
    /// Clean up and sanitize a PDF: remove permissions / flatten forms / remove actions / remove signatures / remove annotations / clean metadata
    ///
    /// Without any --xxx switch everything is done
    #[command(
        after_long_help = "Examples:\n  Clean everything:\n    pdf-knife sanitize -i a.pdf -o b.pdf\n\n  Only remove permissions + signatures:\n    pdf-knife sanitize -i a.pdf -o b.pdf --remove-perms --remove-sigs\n\n  Remove annotations and clean metadata:\n    pdf-knife sanitize -i a.pdf -o b.pdf --remove-annots --clean-meta"
    )]
    Sanitize {
        /// Input PDF file path
        #[arg(short, long)]
        input: PathBuf,
        /// Output PDF file path
        #[arg(short, long)]
        output: PathBuf,
        /// Remove encryption permission restrictions (deletes the Encrypt dictionary and Perms flags)
        #[arg(long)]
        remove_perms: bool,
        /// Flatten AcroForm forms (merge field appearances into the page content, then delete AcroForm)
        #[arg(long)]
        flatten_forms: bool,
        /// Delete AcroForm forms directly (no flattening; --flatten-forms wins when both are given)
        #[arg(long)]
        remove_forms: bool,
        /// Remove all page- and document-level actions (AA / OpenAction / URI / Launch …)
        #[arg(long)]
        remove_actions: bool,
        /// Delete digital signatures (/Sig fields + SigFlags)
        #[arg(long)]
        remove_sigs: bool,
        /// Delete all page annotations (Annots)
        #[arg(long)]
        remove_annots: bool,
        /// Clean document metadata (Info dictionary / Metadata stream / Permissions)
        #[arg(long)]
        clean_meta: bool,
    },
    /// Remove PDF watermarks (eight types: annotation / text / curve / path / trace / form / image / pattern)
    ///
    /// Without any --xxx type switch, all eight types are detected and removed.
    #[command(
        after_long_help = "Examples:\n  Remove all watermark types:\n    pdf-knife remove-watermark -i a.pdf -o b.pdf\n\n  Only annotation and image watermarks:\n    pdf-knife remove-watermark -i a.pdf -o b.pdf --annot --image\n\n  Precise keyword match (only watermarks containing [CONFIDENTIAL]):\n    pdf-knife remove-watermark -i a.pdf -o b.pdf --keyword CONFIDENTIAL\n\n  Preview what would be removed (no file written):\n    pdf-knife remove-watermark -i a.pdf -o b.pdf --dry-run\n\n  Lower opacity threshold (default 0.8; smaller = more conservative):\n    pdf-knife remove-watermark -i a.pdf -o b.pdf --opacity-threshold 0.5"
    )]
    RemoveWatermark {
        /// Input PDF file path
        #[arg(short, long)]
        input: PathBuf,
        /// Output PDF file path
        #[arg(short, long)]
        output: PathBuf,
        /// Page number (from 1, default page 1; mutually exclusive with --pages/--all-pages)
        #[arg(short, long, default_value_t = 1)]
        page: u32,
        /// Page range, e.g. "1,3,5-8" (mutually exclusive with --all-pages)
        #[arg(long)]
        pages: Option<String>,
        /// Process all pages
        #[arg(long)]
        all_pages: bool,
        /// Remove [annotation watermarks]: /Subtype Watermark, Stamp, FreeText … annotations
        #[arg(long)]
        annot: bool,
        /// Remove [text watermarks]: transparent / semi-transparent text in BT…ET blocks (incl. Tr 7 invisible text)
        #[arg(long)]
        text: bool,
        /// Remove [curve watermarks]: decorative paths made of Bézier curves (c/v/y)
        #[arg(long)]
        curve: bool,
        /// Remove [path watermarks]: low-opacity rectangle/polygon fill paths (re/m/l + f/S)
        #[arg(long)]
        path: bool,
        /// Remove [trace watermarks]: smear/imprint layers that reference a very low-opacity ExtGState via gs
        #[arg(long)]
        trace: bool,
        /// Remove [form watermarks]: AcroForm widget fields whose name contains a watermark keyword
        #[arg(long)]
        form: bool,
        /// Remove [image watermarks]: XObject images with an SMask (alpha channel) or a keyword in the name
        #[arg(long)]
        image: bool,
        /// Remove [pattern watermarks]: Form XObjects (Do) whose content looks like a watermark
        #[arg(long)]
        pattern: bool,
        /// Opacity threshold (0.0–1.0; layers below it count as watermark layers; default 0.8)
        ///
        /// e.g. 0.5: only layers with opacity < 50% are treated as watermarks (more conservative);
        /// 1.0: every layer that is not fully opaque is treated as a watermark (more aggressive).
        #[arg(long, default_value_t = 0.8)]
        opacity_threshold: f32,
        /// Watermark keyword (repeatable), matched against text / field names / resource names
        ///
        /// Example: --keyword watermark --keyword CONFIDENTIAL
        /// Without it a built-in list is used (watermark / draft / confidential and their Chinese equivalents …)
        #[arg(long, num_args = 1..)]
        keyword: Vec<String>,
        /// Preview mode: only print what would be removed; do not write the file
        #[arg(long)]
        dry_run: bool,

        /// Content-stream search patterns (separate several with |); the q…Q / BT…ET block containing a match is removed
        ///
        /// Three formats:
        ///   1. hex byte string  "226409A018411C5F" (matches the hex of Tj/TJ string bytes)
        ///   2. 0x-prefixed hex  "0x40BAFAD0A1C8BABDB2CA" (same, literal starting with 0x)
        ///   3. operator pattern "/Image5 Do" or "/KSPX* Do" (wildcards * ?)
        ///
        /// Example: --stream-search "226409A018411C5F|6211662F6C345370"
        #[arg(long)]
        stream_search: Option<String>,

        /// Also search XObject resource content streams (with --stream-search)
        ///
        /// When a match is found in a Form XObject's content stream, the Do block that paints it is removed from the page
        #[arg(long)]
        search_resource_streams: bool,

        /// Delete image resources (XObject/Image) by index, counting from the start or from the end
        ///
        /// Format:
        ///   "1,3-4"  → delete image resources 1, 3 and 4 (1-based, from the start)
        ///   "-1-3"   → delete the last through the third-to-last image resource (range from the end)
        ///   "-1"     → delete the last image resource
        ///
        /// Example: --res-del "-1-3" (delete the last three)
        #[arg(long)]
        res_del: Option<String>,

        /// Skip (keep) image resources by index, with --res-del or automatic image-watermark detection
        ///
        /// Same format as --res-del: "-1" keeps the last one, "1,3" keeps the 1st and 3rd
        ///
        /// Example: --res-skip "-1" (delete every image resource except the last one)
        #[arg(long)]
        res_skip: Option<String>,
    },
    /// [Android port] Smart Auto Remove: analyze all pages, find repeated headers/footers/logos/brand bars
    /// and watermarks with a scoring engine, remove the selected ones in verified passes
    AutoClean {
        /// Input PDF file
        input: PathBuf,
        /// Output PDF file (default: <input>_clean.pdf)
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Only analyze and list candidates; write no PDF
        #[arg(long)]
        dry_run: bool,
        /// Share of pages an element must repeat on to count as repeated (0-1, min 2 pages)
        #[arg(long, default_value_t = 0.6)]
        threshold: f64,
        /// Header/footer band height as a fraction of the page height (0-0.5)
        #[arg(long, default_value_t = 0.12)]
        band: f64,
        /// Position tolerance in points for grouping repeats (DBSCAN epsilon)
        #[arg(long, default_value_t = 12.0)]
        tolerance: f64,
        /// Maximum number of remove → re-analyze passes
        #[arg(long, default_value_t = 5)]
        max_passes: u32,
        /// Beam width of the removal-strategy search
        #[arg(long, default_value_t = 3)]
        beam_width: usize,
        /// Also treat page numbers as removable
        #[arg(long)]
        include_page_numbers: bool,
        /// Candidates to remove: ids like "C01,C03", "recommended" (default) or "all" (auto + ask)
        #[arg(long)]
        select: Option<String>,
        /// Candidate ids never to remove, e.g. "C02"
        #[arg(long)]
        exclude: Option<String>,
        /// Extra keywords (brand names, words) that mark an element as a watermark
        #[arg(long, num_args = 0..)]
        keyword: Vec<String>,
        /// Confidence at or above which a candidate is removed automatically
        #[arg(long, default_value_t = 0.70)]
        auto_threshold: f64,
        /// Confidence at or above which a candidate is shown as "ask"
        #[arg(long, default_value_t = 0.45)]
        ask_threshold: f64,
        /// Write a Markdown report to this file
        #[arg(long)]
        report: Option<PathBuf>,
        /// Write a JSON report (candidates, features, reasons, verification) to this file
        #[arg(long)]
        json: Option<PathBuf>,
    },
}

/// Execute an already-parsed command line (logic identical to the original `run`).
pub fn execute(cli: Cli) -> anyhow::Result<()> {
    if let Some(l) = cli.lang.as_deref().and_then(crate::i18n::Lang::parse) {
        crate::i18n::set_lang(l);
    }
    let password = cli.password;
    match cli.command {
        Commands::Extract {
            input,
            page,
            pages,
            all_pages,
            output,
        } => cmd::content::extract(input, page, pages, all_pages, output, &password)?,

        Commands::Import {
            input_pdf,
            output_pdf,
            page,
            stream_file,
            strip_whitespace,
        } => cmd::content::import(
            input_pdf,
            output_pdf,
            page,
            stream_file,
            strip_whitespace,
            &password,
        )?,

        Commands::ListRes {
            input,
            page,
            pages,
            all_pages,
            query,
            name,
            show_stream,
        } => cmd::resources::list_res(
            input,
            page,
            pages,
            all_pages,
            query,
            name,
            show_stream,
            &password,
        )?,

        Commands::TextInfo {
            input,
            page,
            all_pages,
        } => cmd::text::text_info(input, page, all_pages, &password)?,

        Commands::ListOps {
            input,
            page,
            category,
            op,
            stats,
            offsets,
            xobject,
            all_pages,
        } => cmd::content::list_ops(
            input, page, category, op, stats, offsets, xobject, all_pages, &password,
        )?,

        Commands::DeleteOps {
            input,
            output,
            page,
            range,
            skip,
        } => cmd::content::delete_ops(input, output, page, range, skip, &password)?,

        Commands::Replace {
            input,
            output,
            page,
            old,
            new,
            regex,
        } => cmd::content::replace_content(input, output, page, old, new, regex, &password)?,

        Commands::ListImages {
            input,
            page,
            pages,
            all_pages,
        } => cmd::resources::list_images(input, page, pages, all_pages, &password)?,

        Commands::ExtractImage {
            input,
            page,
            res_name,
            output,
        } => cmd::resources::extract_image(input, page, res_name, output, &password)?,

        Commands::HexView {
            input,
            page,
            pages,
            all_pages,
        } => cmd::content::hex_view(input, page, pages, all_pages, &password)?,

        Commands::ListAnnots {
            input,
            page,
            pages,
            all_pages,
        } => cmd::annots::list_annots(input, page, pages, all_pages, &password)?,

        Commands::Inspect {
            input,
            page,
            pages,
            all_pages,
            annots,
            resources,
            raw,
            text,
        } => cmd::text::inspect(
            input, page, pages, all_pages, annots, resources, raw, text, &password,
        )?,

        Commands::DelRes {
            input,
            output,
            page,
            res_type,
            res_name,
        } => cmd::resources::del_res(input, output, page, res_type, res_name, &password)?,

        Commands::Obj {
            input,
            id,
            trailer,
            catalog,
            stream,
        } => cmd::obj_view::obj(input, id, trailer, catalog, stream, &password)?,

        Commands::FontInfo {
            input,
            page,
            pages,
            all_pages,
            name,
            cmap,
            widths,
        } => {
            cmd::obj_view::font_info(input, page, pages, all_pages, name, cmap, widths, &password)?
        }

        Commands::PageInfo {
            input,
            page,
            set_box,
            rect,
            output,
            rotate,
            set_rotate,
        } => cmd::page::page_info(
            input, page, set_box, rect, output, rotate, set_rotate, &password,
        )?,

        Commands::Outline { input, depth } => cmd::document::outline(input, depth, &password)?,

        Commands::AutoOutline {
            input,
            output,
            title_prefix,
            detect_headings,
            hierarchical,
            preview_headings,
            min_font_size,
            max_per_page,
            chapter_pattern,
            section_pattern,
            subsection_pattern,
            fallback_to_pages,
            force,
        } => cmd::document::auto_outline(
            input,
            output,
            title_prefix.unwrap_or_else(|| tr!("Page")),
            detect_headings,
            hierarchical,
            preview_headings,
            min_font_size,
            max_per_page,
            chapter_pattern,
            section_pattern,
            subsection_pattern,
            fallback_to_pages,
            force,
            &password,
        )?,

        Commands::PageOp {
            input,
            output,
            delete,
            rotate,
            keep,
            reorder,
        } => cmd::page::page_op(input, output, delete, rotate, keep, reorder, &password)?,

        Commands::DocInfo { input } => cmd::document::doc_info(input, &password)?,

        Commands::Analyze {
            input,
            page,
            pages,
            all_pages,
        } => cmd::analyze::analyze(input, page, pages, all_pages, &password)?,

        Commands::Merge {
            inputs,
            pages,
            output,
        } => cmd::page::merge(inputs, pages, output, &password)?,

        Commands::SetObj {
            input,
            output,
            id,
            key,
            value,
        } => cmd::obj_view::set_obj(input, output, id, key, value, &password)?,

        Commands::PatchOp {
            input,
            output,
            page,
            obj_id,
            index,
            operator,
            operands,
            xobject,
        } => cmd::content::patch_op(
            input, output, page, obj_id, index, operator, operands, xobject, &password,
        )?,

        Commands::InsertOp {
            input,
            output,
            page,
            obj_id,
            index,
            operator,
            operands,
            xobject,
        } => cmd::content::insert_op(
            input, output, page, obj_id, index, operator, operands, xobject, &password,
        )?,

        Commands::Sanitize {
            input,
            output,
            remove_perms,
            flatten_forms,
            remove_forms,
            remove_actions,
            remove_sigs,
            remove_annots,
            clean_meta,
        } => cmd::document::sanitize(
            input,
            output,
            remove_perms,
            flatten_forms,
            remove_forms,
            remove_actions,
            remove_sigs,
            remove_annots,
            clean_meta,
            &password,
        )?,

        Commands::AutoClean {
            input,
            output,
            dry_run,
            threshold,
            band,
            tolerance,
            max_passes,
            beam_width,
            include_page_numbers,
            select,
            exclude,
            keyword,
            auto_threshold,
            ask_threshold,
            report,
            json,
        } => cmd::auto::auto_clean(
            cmd::auto::Options {
                input,
                output,
                dry_run,
                params: cmd::auto::engine::Params {
                    threshold,
                    band,
                    tol: tolerance,
                    include_page_numbers,
                    keywords: keyword,
                    auto_t: auto_threshold,
                    ask_t: ask_threshold,
                },
                max_passes,
                beam_width,
                select,
                exclude,
                report,
                json,
            },
            &password,
        )?,
        Commands::RemoveWatermark {
            input,
            output,
            page,
            pages,
            all_pages,
            annot,
            text,
            curve,
            path,
            trace,
            form,
            image,
            pattern,
            opacity_threshold,
            keyword,
            dry_run,
            stream_search,
            search_resource_streams,
            res_del,
            res_skip,
        } => cmd::watermark::remove_watermark(
            input,
            output,
            pages,
            all_pages,
            page,
            annot,
            text,
            curve,
            path,
            trace,
            form,
            image,
            pattern,
            opacity_threshold,
            keyword,
            dry_run,
            stream_search,
            search_resource_streams,
            res_del,
            res_skip,
            &password,
        )?,
    }

    Ok(())
}

/// Parse an argument vector (argv[0] = program name) with the original clap
/// definition and execute it, without ever calling `process::exit`.
///
/// `--help` / `--version` output is printed to stdout and treated as success;
/// any other parse error is returned as an `Err` carrying clap's rendered message.
pub fn run_from_args<I, T>(args: I) -> anyhow::Result<()>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    use clap::error::ErrorKind;
    use clap::{CommandFactory, FromArgMatches};
    let args: Vec<std::ffi::OsString> = args.into_iter().map(Into::into).collect();
    crate::i18n::set_lang(crate::i18n::lang_from_args(&args));
    let cmd = crate::i18n::localize_command(Cli::command());
    match cmd.try_get_matches_from(args).and_then(|m| Cli::from_arg_matches(&m)) {
        Ok(cli) => execute(cli),
        Err(e) => match e.kind() {
            ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => {
                print!("{}", e.render());
                Ok(())
            }
            _ => Err(anyhow::anyhow!("{}", crate::i18n::clap_error(&e))),
        },
    }
}
