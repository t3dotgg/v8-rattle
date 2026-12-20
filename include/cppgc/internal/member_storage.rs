// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/member-storage.h

use crate::include::cppgc::internal::api_constants::{
    CACHELINE_SIZE, CAGED_HEAP_RESERVATION_ALIGNMENT, POINTER_COMPRESSION_SHIFT,
};
use crate::include::cppgc::sentinel_pointer::SentinelPointer;
use crate::lib::atomic::{AtomicBasePerThreadSynchState, AtomicBaseVoid, AtomicU32, MEMORY_ORDER_RELAXED};
use crate::src::heap::cppgc_internal::member_storage::G_BASE;
use crate::src::heap::cppgc_internal::visitor::Call;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CageBaseGlobal {
    pub _empty: u8,
}

#[repr(C, align(64))]
#[derive(Clone, Copy)]
pub struct CageBaseGlobalBase {
    pub cache_line: [i8; CACHELINE_SIZE],
}

impl CageBaseGlobalBase {
    #[inline(always)]
    pub unsafe fn base(&self) -> *mut usize { &raw const self.cache_line as *mut usize }
}

impl CageBaseGlobal {
    #[inline(always)]
    pub unsafe fn get() -> usize { *(*G_BASE.p()).base() }

    #[inline(always)]
    pub unsafe fn is_set() -> bool { (*(*G_BASE.p()).base() & !Self::LOWER_HALF_WORD_MASK) != 0 }

    /// We keep the lower halfword as ones to speed up decompression.
    pub const LOWER_HALF_WORD_MASK: usize = CAGED_HEAP_RESERVATION_ALIGNMENT - 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedPointer {
    /// All constructors initialize `value`. Do not add a default value here as it
    /// results in a non-atomic write on some builds, even when the atomic version
    /// of the constructor is used.
    pub value: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedPointerAtomicInitializerTag {
    pub _empty: u8,
}

impl CompressedPointer {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { value: 0 } }

    #[inline(always)]
    pub unsafe fn construct(this: *mut Self, value: *const rt::c_void, p2: CompressedPointerAtomicInitializerTag) {
        Self::store_atomic(this, value);
    }

    #[inline(always)]
    pub unsafe fn with_ptr(ptr: *const rt::c_void) -> Self { Self { value: Self::compress(ptr) } }

    #[inline(always)]
    pub unsafe fn load(self) -> *const rt::c_void { Self::decompress(self.value) }

    #[inline(always)]
    pub unsafe fn load_atomic(this: *const Self) -> *const rt::c_void {
        Self::decompress(AtomicBasePerThreadSynchState::load(
            &raw const (*(&raw const (*this).value as *const AtomicU32)).base.base,
            MEMORY_ORDER_RELAXED,
        ))
    }

    #[inline(always)]
    pub unsafe fn store_atomic(this: *mut Self, value: *const rt::c_void) {
        AtomicBasePerThreadSynchState::store(
            &raw mut (*(&raw mut (*this).value as *mut AtomicU32)).base.base,
            Self::compress(value),
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline(always)]
    pub unsafe fn clear(this: *mut Self) { (*this).value = 0; }

    #[inline(always)]
    pub unsafe fn is_cleared(self) -> bool { self.value == 0 }

    #[inline(always)]
    pub unsafe fn is_sentinel(self) -> bool { self.value == Self::COMPRESSED_SENTINEL }
}

#[inline(always)]
pub unsafe fn eq(a: CompressedPointer, b: CompressedPointer) -> bool { a.value == b.value }

impl CompressedPointer {
    #[inline(always)]
    pub unsafe fn compress(ptr: *const rt::c_void) -> u32 {
        const {
            assert!(
                SentinelPointer::SENTINEL_VALUE == (1i32 << POINTER_COMPRESSION_SHIFT) as isize,
                "The compression scheme relies on the sentinel encoded as 1 << kPointerCompressionShift"
            )
        };
        let uptr = ptr as usize;
        // Shift the pointer and truncate.
        let compressed = (uptr >> POINTER_COMPRESSION_SHIFT) as u32;
        // Normal compressed pointers must have the MSB set. This is guaranteed by
        // the cage alignment.
        compressed
    }

    #[inline(always)]
    pub unsafe fn decompress(ptr: u32) -> *mut rt::c_void {
        let base = CageBaseGlobal::get();
        Self::decompress_with_base(ptr, base)
    }

    #[inline(always)]
    pub unsafe fn decompress_with_base(ptr: u32, base: usize) -> *mut rt::c_void {
        // Sign-extend compressed pointer to full width. This ensure that normal
        // pointers have only 1s in the base part of the address. It's also
        // important to shift the unsigned value, as otherwise it would result in
        // undefined behavior.
        let mask = (ptr as i32 as usize) << POINTER_COMPRESSION_SHIFT;
        // Set the base part of the address for normal compressed pointers. Note
        // that nullptr and the sentinel value do not have 1s in the base part and
        // remain as-is in this operation.
        (mask & base) as *mut rt::c_void
    }

    pub const COMPRESSED_SENTINEL: u32 = (SentinelPointer::SENTINEL_VALUE >> POINTER_COMPRESSION_SHIFT) as u32;
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

impl New for CompressedPointer {
    #[inline(always)]
    unsafe fn new() -> Self { CompressedPointer::new() }
}

pub trait New_2: Sized {
    unsafe fn new(ptr: *const rt::c_void) -> Self;
}

impl New_2 for CompressedPointer {
    #[inline(always)]
    unsafe fn new(ptr: *const rt::c_void) -> Self { CompressedPointer::with_ptr(ptr) }
}

pub trait LoadAtomic: Sized {
    unsafe fn load_atomic(this: *const Self) -> *const rt::c_void;
}

impl LoadAtomic for CompressedPointer {
    #[inline(always)]
    unsafe fn load_atomic(this: *const Self) -> *const rt::c_void { CompressedPointer::load_atomic(this) }
}

pub trait StoreAtomic: Sized {
    unsafe fn store_atomic(this: *mut Self, value: *const rt::c_void);
}

impl StoreAtomic for CompressedPointer {
    #[inline(always)]
    unsafe fn store_atomic(this: *mut Self, value: *const rt::c_void) { CompressedPointer::store_atomic(this, value) }
}

pub trait Eq: Sized {
    unsafe fn eq(a: Self, b: Self) -> bool;
}

impl Eq for CompressedPointer {
    #[inline(always)]
    unsafe fn eq(a: Self, b: Self) -> bool { eq(a, b) }
}

impl CompressedPointer {
    /// For a given memory `address`, this method iterates all possible pointers
    /// that can be reasonably recovered with the current compression scheme and
    /// passes them to `callback`.
    #[inline(always)]
    pub unsafe fn visit_possible_pointers<Callback: Copy>(address: *const rt::c_void, callback: Callback)
    where
        Callback: Call,
    {
        let base = CageBaseGlobal::get();
        // We may have random compressed pointers on stack (e.g. due to inlined
        // collections). These could be present in both halfwords.
        let compressed_low = address as usize as u32;
        <Callback as Call>::call(&raw const callback, Self::decompress_with_base(compressed_low, base));
        let compressed_high = (address as usize).wrapping_shr((size_of::<u32>() * 8) as u32) as u32;
        <Callback as Call>::call(&raw const callback, Self::decompress_with_base(compressed_high, base));
        // Iterate possible intermediate values, see `decompress()`. The intermediate
        // value of decompressing is a 64-bit value where 35 bits are the offset. We
        // don't assume sign extension is stored and recover that part.
        //
        // Note that this case conveniently also recovers the full pointer.
        let intermediate_sign_extended = address as usize | SIGN_EXTENSION_MASK;
        <Callback as Call>::call(&raw const callback, (intermediate_sign_extended & base) as *mut rt::c_void);
    }
}

pub const SIGN_EXTENSION_MASK: usize = !((1 << (size_of::<u32>() * 8 + POINTER_COMPRESSION_SHIFT as usize)) - 1);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawPointer {
    /// All constructors initialize `ptr`. Do not add a default value here as it
    /// results in a non-atomic write on some builds, even when the atomic version
    /// of the constructor is used.
    pub ptr: *const rt::c_void,
}

impl RawPointer {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { ptr: std::ptr::null::<rt::c_void>() } }

    #[inline(always)]
    pub unsafe fn with_ptr(ptr: *const rt::c_void) -> Self { Self { ptr } }

    #[inline(always)]
    pub unsafe fn load(self) -> *const rt::c_void { self.ptr }

    #[inline(always)]
    pub unsafe fn load_atomic(this: *const Self) -> *const rt::c_void {
        AtomicBaseVoid::load(&raw const (*this).ptr as *const AtomicBaseVoid, MEMORY_ORDER_RELAXED)
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn store_atomic(this: *mut Self, ptr: *const rt::c_void) {
        AtomicBaseVoid::store(&raw mut (*this).ptr as *mut AtomicBaseVoid, ptr, MEMORY_ORDER_RELAXED);
    }
}

#[inline(always)]
pub unsafe fn eq_raw_pointer(a: RawPointer, b: RawPointer) -> bool { a.ptr == b.ptr }

impl New for RawPointer {
    #[inline(always)]
    unsafe fn new() -> Self { RawPointer::new() }
}

impl New_2 for RawPointer {
    #[inline(always)]
    unsafe fn new(ptr: *const rt::c_void) -> Self { RawPointer::with_ptr(ptr) }
}

impl LoadAtomic for RawPointer {
    #[inline(always)]
    unsafe fn load_atomic(this: *const Self) -> *const rt::c_void { RawPointer::load_atomic(this) }
}

#[cfg(feature = "unittests")]
impl StoreAtomic for RawPointer {
    #[inline(always)]
    unsafe fn store_atomic(this: *mut Self, ptr: *const rt::c_void) { RawPointer::store_atomic(this, ptr) }
}

impl Eq for RawPointer {
    #[inline(always)]
    unsafe fn eq(a: Self, b: Self) -> bool { eq_raw_pointer(a, b) }
}
