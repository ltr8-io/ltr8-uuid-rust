//! What a read, a write and a check allocate, counted by an allocator of the test's own: nothing,
//! but what a sink grows by. The count is of the calling thread, so no other test of the process
//! is in it.

#![allow(unsafe_code)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use ltr8_uuid::{Form, Uuid, UuidFormat, Variant};

thread_local! {
    /// The allocations, reallocations and bytes asked for, of this thread.
    static COUNT: Cell<(usize, usize, usize)> = const { Cell::new((0, 0, 0)) };
}

struct Counting;

fn add(allocations: usize, reallocations: usize, bytes: usize) {
    // A thread that is being torn down has no count, and is not one of the test's.
    let _ = COUNT.try_with(|count| {
        let (a, r, b) = count.get();
        count.set((a + allocations, r + reallocations, b + bytes));
    });
}

// SAFETY: every call is the system allocator's, and the count is of a `Cell` of the thread.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        add(1, 0, layout.size());
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        add(0, 1, new_size);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        add(1, 0, layout.size());
        unsafe { System.alloc_zeroed(layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// The allocations, reallocations and bytes of a call.
fn counted<T>(call: impl FnOnce() -> T) -> (T, (usize, usize, usize)) {
    COUNT.with(|count| count.set((0, 0, 0)));
    let answer = call();
    (answer, COUNT.with(Cell::get))
}

const TEXT: &str = "f81d4fae-7dec-11d0-a765-00a0c91e6bf6";

/// Every read, quiet read and check allocates nothing, of a text read and of one refused for its
/// syntax or for an option, and so does every write that is refused.
#[test]
fn a_read_a_check_and_a_refusal_allocate_nothing() {
    let ietf = UuidFormat::builder()
        .variants(&[Variant::Ietf])
        .versions(&[4])
        .build()
        .unwrap();
    let long = format!("{TEXT}{}", "0".repeat(1 << 16));
    let texts = [
        TEXT,
        "f81d4fae-7dec",
        "00000000-0000-0000-0000-000000000000",
        &long,
    ];
    let version_4 = ietf.read(&TEXT.replace("11d0", "41d0")).unwrap();
    let mut text_sink = String::new();
    let mut octet_sink: Vec<u8> = Vec::new();
    let compact = TEXT.replace('-', "");
    let braced = format!("{{{TEXT}}}");
    let long_braced = format!("{braced}{}", "0".repeat(1 << 16));
    let texts = [
        &texts[..],
        &[compact.as_str(), braced.as_str(), &long_braced],
    ]
    .concat();
    let forms = [Form::Hyphenated, Form::Compact, Form::Braced];
    let formats: Vec<UuidFormat> = forms
        .iter()
        .flat_map(|&form| {
            [
                UuidFormat::builder().form(form).build().unwrap(),
                UuidFormat::builder()
                    .form(form)
                    .variants(&[Variant::Ietf])
                    .versions(&[4])
                    .build()
                    .unwrap(),
            ]
        })
        .collect();
    let ((), count) = counted(|| {
        for &format in &formats {
            for &text in &texts {
                let read = format.read(text);
                assert_eq!(format.try_read(text), read.ok());
                assert_eq!(format.is_valid(text), read.is_ok());
                assert_eq!(format.read_str(text).is_ok(), read.is_ok());
                assert_eq!(format.try_read_str(text).is_some(), read.is_ok());
                assert_eq!(format.read_value(text, |m, l| m ^ l).is_ok(), read.is_ok());
                assert_eq!(
                    format.try_read_value(text, |m, l| m ^ l).is_some(),
                    read.is_ok()
                );
                assert_eq!(format.is_writable_str(text), read.is_ok());
            }
            for id in [Uuid::nil(), Uuid::max(), version_4] {
                let (most, least) = id.as_u64_pair();
                let writable = format.is_writable(id);
                assert_eq!(format.is_writable_parts(most, least), writable);
                if !writable {
                    assert!(format.write(&mut text_sink, id).is_err());
                    assert!(format.write_parts(&mut octet_sink, most, least).is_err());
                }
            }
        }
        assert!(ietf.write_str(&mut text_sink, TEXT).is_err());
        assert!(ietf.write_str(&mut octet_sink, "f81d4fae").is_err());
    });
    assert_eq!(count, (0, 0, 0));
    assert!(text_sink.is_empty() && octet_sink.is_empty());
}

/// A write allocates only what the sink grows by: nothing where the sink has room, and once, of
/// what the sink asks, where it has none, under every form.
#[test]
fn a_write_allocates_only_what_the_sink_grows_by() {
    let id = UuidFormat::STANDARD.read(TEXT).unwrap();
    let (most, least) = id.as_u64_pair();
    for (format, own) in [
        (UuidFormat::COMPACT, TEXT.replace('-', "")),
        (UuidFormat::BRACED, format!("{{{TEXT}}}")),
    ] {
        let mut text = String::with_capacity(144);
        let mut octets: Vec<u8> = Vec::with_capacity(144);
        let ((), count) = counted(|| {
            format.write(&mut text, id).unwrap();
            format.write(&mut octets, id).unwrap();
            format.write_parts(&mut text, most, least).unwrap();
            format.write_str(&mut octets, &own).unwrap();
        });
        assert_eq!(count, (0, 0, 0));
        assert_eq!((text, octets), (own.repeat(2), own.repeat(2).into_bytes()));
        let (text, count) = counted(|| {
            let mut text = String::new();
            format.write(&mut text, id).unwrap();
            text
        });
        assert_eq!((text, count.0, count.1), (own, 1, 0));
    }
    let mut text = String::with_capacity(144);
    let mut octets: Vec<u8> = Vec::with_capacity(144);
    let ((), count) = counted(|| {
        UuidFormat::STANDARD.write(&mut text, id).unwrap();
        UuidFormat::STANDARD.write(&mut octets, id).unwrap();
        UuidFormat::STANDARD
            .write_parts(&mut text, most, least)
            .unwrap();
        UuidFormat::STANDARD.write_str(&mut octets, TEXT).unwrap();
    });
    assert_eq!(count, (0, 0, 0));
    assert_eq!(text, TEXT.repeat(2));
    assert_eq!(octets, TEXT.repeat(2).as_bytes());

    let (text, count) = counted(|| {
        let mut text = String::new();
        UuidFormat::STANDARD.write(&mut text, id).unwrap();
        text
    });
    assert_eq!((text.as_str(), count.0, count.1), (TEXT, 1, 0));
}
