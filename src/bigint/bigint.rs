// Copyright 2021 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/bigint-inl.h, src/bigint/bigint.h

use std::ptr;
use crate::lib::memory::{UniquePtrArrayArray, default_delete, unique_ptr};
use crate::lib::utility::pair;
use crate::src::copies::lib::utility::swap_mut_digits;
use crate::src::numbers::conversions::Parse;
use rt::{Place as _, Ptr, Text as _};

/// 64-bit platform.
pub const LOG2_DIGIT_BITS: i32 = 6;

pub const DIGIT_BITS: i32 = 1 << LOG2_DIGIT_BITS;

const _: () = assert!(DIGIT_BITS as usize == 8 * size_of::<usize>(), "inconsistent type sizes");

/// Describes an array of digits, also known as a BigInt. Unsigned.
/// Does not own the memory it points at, and only gives read-only access to it.
/// Digits are stored in little-endian order.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Digits {
    pub digits: Ptr<usize>,
    pub len: u32,
}

impl Digits {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().digits = other.digits;
        self.m().len = other.len;
        self.p()
    }

    /// This is the constructor intended for public consumption.
    #[inline]
    pub unsafe fn with_mem(mem: Ptr<usize>, len: u32) -> Self { Self::with_mem_mut(mem, len) }

    #[inline]
    pub unsafe fn with_mem_mut(mem: Ptr<usize>, len: u32) -> Self {
        // Require 4-byte alignment (even on 64-bit platforms).
        // TODO(jkummerow): See if we can tighten BigInt alignment in V8 to
        // system pointer size, and raise this requirement to that.
        Self { digits: mem, len }
    }

    /// Provides a "slice" view into another Digits object.
    #[inline]
    pub unsafe fn with_src(src: Self, offset: u32, len: u32) -> Self {
        // offset > src.len is fine, but if offset looks like an underflow just
        // happened, that's suspicious.
        Self {
            digits: src.digits.offset(offset as isize),
            len: len.min(if src.len > offset { src.len.wrapping_sub(offset) } else { 0 }),
        }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self::with_mem_mut(Ptr::null(), 0) }

    /// Alternative way to get a "slice" view into another Digits object.
    #[inline]
    pub unsafe fn add(&self, i: u32) -> Self {
        Self::with_mem_mut(self.digits.offset(i as isize), self.len.wrapping_sub(i))
    }

    /// Provides access to individual digits.
    #[inline]
    pub unsafe fn index(&self, i: u32) -> usize { self.read_4byte_aligned(i) }

    /// Convenience accessor for the most significant digit.
    #[inline]
    pub unsafe fn msd(&self) -> usize { self.read_4byte_aligned(self.len.wrapping_sub(1)) }

    /// Checks "pointer equality" (does not compare digits contents).
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.digits == other.digits && self.len == other.len }

    /// Decrements {len} until there are no leading zero digits left.
    #[inline]
    pub unsafe fn normalize(&self) {
        while self.len > 0 && self.msd() == 0 {
            self.m().len = self.len.wrapping_sub(1);
        }
    }

    /// Unconditionally drops exactly one leading zero digit.
    #[inline]
    pub unsafe fn trim_one(&self) { self.m().len = self.len.wrapping_sub(1); }

    #[inline]
    pub unsafe fn len(&self) -> u32 { self.len }

    #[inline]
    pub unsafe fn digits(self) -> Ptr<usize> { self.digits }

    /// We require externally-provided digits arrays to be 4-byte aligned, but
    /// not necessarily 8-byte aligned; so on 64-bit platforms we use memcpy
    /// to allow unaligned reads.
    #[inline]
    pub unsafe fn read_4byte_aligned(&self, i: u32) -> usize {
        if size_of::<usize>() == 4 {
            *self.digits.offset(i as isize)
        } else {
            let result: usize = self.digits.offset(i as isize).read_unaligned();
            result
        }
    }
}

/// Writable version of a Digits array.
/// Does not own the memory it points at.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RWDigits {
    pub base: Digits,
}

rt::derives!(RWDigits, base: Digits);

/// 64-bit platform. We only require digits arrays to be 4-byte aligned,
/// so we use a wrapper class to allow regular array syntax while
/// performing unaligned memory accesses under the hood.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WritableDigitReference {
    pub ptr: Ptr<u32>,
}

impl WritableDigitReference {
    /// Support "X[i] = x" notation.
    #[inline]
    pub unsafe fn assign(&self, digit: usize) { self.ptr.cast::<usize>().write_unaligned(digit); }

    /// Support "X[i] = Y[j]" notation.
    #[inline]
    pub unsafe fn assign_writable_digit_reference(&self, src: Self) -> Ptr<Self> {
        rt::memcpy_inline(self.ptr.cast::<rt::c_void>(), src.ptr.cast::<rt::c_void>(), size_of::<usize>());
        self.p()
    }

    /// Support "x = X[i]" notation.
    #[inline]
    pub unsafe fn to_usize(&self) -> usize {
        let result: usize = self.ptr.cast::<usize>().read_unaligned();
        result
    }

    /// Primary constructor.
    #[inline]
    pub unsafe fn new(ptr: Ptr<usize>) -> Self { Self { ptr: ptr.cast() } }
}

impl RWDigits {
    #[inline]
    pub unsafe fn new(mem: Ptr<usize>, len: u32) -> Self { Self { base: Digits::with_mem_mut(mem, len) } }

    #[inline]
    pub unsafe fn with_src(src: Self, offset: u32, len: u32) -> Self {
        Self { base: Digits::with_src(src.base, offset, len) }
    }

    #[inline]
    pub unsafe fn add(&self, i: u32) -> Self { Self::new(self.digits.offset(i as isize), self.len.wrapping_sub(i)) }

    #[inline]
    pub unsafe fn index(&self, i: u32) -> WritableDigitReference {
        WritableDigitReference::new(self.digits.offset(i as isize))
    }

    #[inline]
    pub unsafe fn digits(&self) -> Ptr<usize> { self.digits }

    #[inline]
    pub unsafe fn set_len(&self, len: u32) { self.m().len = len; }

    #[inline]
    pub unsafe fn clear(&self) {
        rt::memset(self.digits.cast::<rt::c_void>(), 0i32, self.len as usize * size_of::<usize>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Platform {
    pub vptr: Ptr<rt::Table>,
}

impl Platform {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(PLATFORM_VTABLE)) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformDeleter {
    pub platform: Ptr<Platform>,
}

impl PlatformDeleter {
    #[inline]
    pub unsafe fn new(platform: Ptr<Platform>) -> Self { Self { platform } }

    #[inline]
    pub unsafe fn call(self, ptr: Ptr<usize>) { self.platform.free(ptr); }
}

impl Platform {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<PlatformVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    /// Embedders can choose their own allocator for temporary buffers.
    #[inline(always)]
    pub unsafe fn allocate(&self, count: usize) -> Ptr<usize> {
        Ptr::new(((*self.p().cast::<Ptr<PlatformVtable>>()).allocate)(self.p().raw(), count))
    }

    #[inline(always)]
    pub unsafe fn free(&self, ptr: Ptr<usize>) {
        ((*self.p().cast::<Ptr<PlatformVtable>>()).free)(self.p().raw(), ptr.raw())
    }

    /// This method will be queried every now and then by long-running operations,
    /// giving embedders the ability to interrupt such operations.
    #[inline(always)]
    pub unsafe fn interrupt_requested(&self) -> bool {
        ((*self.p().cast::<Ptr<PlatformVtable>>()).interrupt_requested)(self.p().raw())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformVtable {
    pub destroy: unsafe fn(*mut Platform),
    pub delete: unsafe fn(*mut Platform),
    pub allocate: unsafe fn(*mut Platform, usize) -> *mut usize,
    pub free: unsafe fn(*mut Platform, *mut usize),
    pub interrupt_requested: unsafe fn(*mut Platform) -> bool,
}

pub static PLATFORM_VTABLE: rt::Const<(rt::VTable<PlatformVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PlatformVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        allocate: |p0, p1| rt::pure_virtual(),
        free: |p0, p1| rt::pure_virtual(),
        interrupt_requested: |p0| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatform {
    pub base: Platform,
}

rt::derives!(DefaultPlatform, base: Platform);

impl DefaultPlatform {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Platform::new() };
        this.vptr = Ptr::new(rt::table!(DEFAULT_PLATFORM_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { Platform::destroy(self); }

    #[inline]
    pub unsafe fn allocate(&self, count: usize) -> Ptr<usize> {
        rt::operator_new_array(rt::array_size::<usize>(count, 0)).cast()
    }

    #[inline]
    pub unsafe fn free(&self, ptr: Ptr<usize>) {
        if !ptr.is_null() {
            rt::operator_delete_array(ptr.cast::<rt::c_void>());
        }
    }

    #[inline]
    pub unsafe fn interrupt_requested(&self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformVtable {
    pub destroy: unsafe fn(*mut DefaultPlatform),
    pub delete: unsafe fn(*mut DefaultPlatform),
    pub allocate: unsafe fn(*mut DefaultPlatform, usize) -> *mut usize,
    pub free: unsafe fn(*mut DefaultPlatform, *mut usize),
    pub interrupt_requested: unsafe fn(*mut DefaultPlatform) -> bool,
}

pub static DEFAULT_PLATFORM_VTABLE: rt::Const<(rt::VTable<DefaultPlatformVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DefaultPlatformVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        allocate: |p0, p1| unsafe { (*p0).allocate(p1).raw() },
        free: |p0, p1| unsafe { (*p0).free(Ptr::new(p1)) },
        interrupt_requested: |p0| unsafe { (*p0).interrupt_requested() },
    },
},));

/// RightShiftState is provided by right_shift_result_length and used by the actual
/// right_shift to avoid some recomputation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RightShiftState {
    pub must_round_down: bool,
}

impl RightShiftState {
    #[inline]
    pub unsafe fn new() -> Self { Self { must_round_down: false } }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Ok,
    Interrupted,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Processor {
    /// TODO(jkummerow): Consider merging ProcessorImpl and Processor.
    pub platform: unique_ptr<Platform, default_delete<Platform>>,
    pub status: Status,
    pub work_estimate: usize,
    pub small_scratch: UniquePtrArrayArray<PlatformDeleter, usize>,
    pub cached_inverse_storage: UniquePtrArrayArray<PlatformDeleter, usize>,
    pub cached_divisor: RWDigits,
    pub cached_inverse: RWDigits,
    pub cached_inverse_allocated_length: u32,
    pub divisor_count: i32,
    pub cached_mod_fold_factor: usize,
}
const _: () = assert!(Processor::SMALL_SCRATCH_SIZE >= Processor::MAX_CACHED_MOD_DIVISOR_SIZE * 3 + 1);

/// Use this for any std::unique_ptr holding an instance of {Processor}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessorDestroyer {
    pub _empty: u8,
}

impl ProcessorDestroyer {
    #[inline]
    pub unsafe fn call(&self, proc: Ptr<Processor>) { proc.dispose(); }
}

impl Processor {
    /// Takes ownership of {platform}.
    #[inline]
    pub unsafe fn make(platform: Ptr<Platform>) -> Ptr<Self> {
        rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new(platform))
    }

    /// Modulo division that's optimized for small inputs and repeatedly-used
    /// divisors. {cached_mod_make_inverse} must be called first; the divisor {B}
    /// given to it will be reused by {cached_mod}.
    /// Note: {cached_mod} uses schoolbook multiplication internally, so the
    /// value of {MAX_CACHED_MOD_DIVISOR_SIZE} shouldn't be much bigger than
    /// {KARATSUBA_THRESHOLD} defined in {bigint-inl.h}.
    /// 32 digits is enough for 2048 bit divisors on a 64-bit platform.
    pub const MAX_CACHED_MOD_DIVISOR_SIZE: u32 = 32;

    #[inline]
    pub unsafe fn get_cached_divisor(&self) -> Ptr<Digits> { self.cached_divisor.base.p() }

    pub unsafe fn get_cached_divisor_raw(p0: *mut Self) -> *mut Digits { (*p0).get_cached_divisor().raw() }

    /// To help callers determine divisors that are worth caching, we offer
    /// a counter.
    #[inline]
    pub unsafe fn inc_divisor_count(&self) -> i32 {
        self.m().divisor_count = self.divisor_count.wrapping_add(1);
        self.divisor_count
    }

    #[inline]
    pub unsafe fn reset_divisor_count(&self) { self.m().divisor_count = 1; }

    /// Callers that want to ensure that the next small operation won't be the
    /// one that exhausts the interrupt check budget and thereby causes an
    /// interrupt check can call this to reset the budget.
    #[inline]
    pub unsafe fn reset_interrupt_check_budget(&self) { self.m().work_estimate = 0; }

    #[inline]
    pub unsafe fn platform(&self) -> Ptr<Platform> { self.platform.get() }

    pub unsafe fn platform_raw(p0: *mut Self) -> *mut Platform { (*p0).platform().raw() }

    #[inline]
    pub unsafe fn new(platform: Ptr<Platform>) -> Self {
        Self {
            platform: unique_ptr::with_ptr(platform),
            status: Status::Ok,
            work_estimate: 0,
            small_scratch: UniquePtrArrayArray::<PlatformDeleter, usize>::with_ptrrtcvoid(
                Ptr::null(),
                PlatformDeleter::new(platform),
            ),
            cached_inverse_storage: UniquePtrArrayArray::<PlatformDeleter, usize>::with_ptrrtcvoid(
                Ptr::null(),
                PlatformDeleter::new(platform),
            ),
            cached_divisor: RWDigits::new(Ptr::null(), 0),
            cached_inverse: RWDigits::new(Ptr::null(), 0),
            cached_inverse_allocated_length: 0,
            divisor_count: 0,
            cached_mod_fold_factor: 0,
        }
    }

    /// Use {Destroy} or {Destroyer} instead of the destructor directly.
    #[inline]
    pub unsafe fn destroy(&self) {
        self.cached_inverse_storage.destroy_2();
        self.small_scratch.destroy_2();
        self.platform.destroy::<(), (), (), ()>();
    }

    /// Number of digits to keep around, to reduce the number of allocations.
    /// Arbitrarily chosen; should be large enough to hold a few scratch areas
    /// for commonly-occurring BigInt sizes. In particular, make it large enough
    /// for the needs of {cached_mod}.
    pub const SMALL_SCRATCH_SIZE: u32 = 100;

    #[inline]
    pub unsafe fn get_small_scratch(&self) -> RWDigits {
        if !self.small_scratch.to_bool() {
            self.small_scratch.reset_with_ptr(self.platform.allocate(Self::SMALL_SCRATCH_SIZE as usize));
        }
        RWDigits::new(self.small_scratch.get(), Self::SMALL_SCRATCH_SIZE)
    }

    pub unsafe fn get_small_scratch_raw(p0: *mut Self) -> RWDigits { (*p0).get_small_scratch() }

    #[inline]
    pub unsafe fn get_small_scratch_no_check(&self) -> RWDigits {
        RWDigits::new(self.small_scratch.get(), Self::SMALL_SCRATCH_SIZE)
    }

    #[inline]
    pub unsafe fn get_cached_inverse(&self) -> Ptr<Digits> { self.cached_inverse.base.p() }

    #[inline]
    pub unsafe fn get_cached_mod_fold_factor(&self) -> usize { self.cached_mod_fold_factor }

    #[inline]
    pub unsafe fn set_cached_mod_fold_factor(&self, factor: usize) { self.m().cached_mod_fold_factor = factor; }
}

#[inline]
pub unsafe fn add_result_length(x_length: u32, y_length: u32) -> u32 { x_length.max(y_length).wrapping_add(1) }

#[inline]
pub unsafe fn add_signed_result_length(x_length: u32, y_length: u32, same_sign: bool) -> u32 {
    if same_sign { add_result_length(x_length, y_length) } else { x_length.max(y_length) }
}

#[inline]
pub unsafe fn subtract_signed_result_length(x_length: u32, y_length: u32, same_sign: bool) -> u32 {
    if same_sign { x_length.max(y_length) } else { add_result_length(x_length, y_length) }
}

#[inline]
pub unsafe fn multiply_result_length(x: Digits, y: Digits) -> u32 { x.len().wrapping_add(y.len()) }

#[inline]
pub unsafe fn modulo_result_length(b: Digits) -> u32 { b.len() }

#[inline]
pub unsafe fn as_uint_n_neg_result_length(n: u32) -> u32 { n.wrapping_sub(1) / DIGIT_BITS as u32 + 1 }

macro_rules! check {
    ($cond:expr, $text:literal, $n:literal, $text_2:literal) => {
        if !$cond {
            crate::lib::ostream::print_str(
                crate::lib::ostream::print_str(
                    crate::lib::ostream::print_str(crate::imports::cerr.p(), $text.p()),
                    c":".p(),
                )
                .shl_i32($n),
                c": ".p(),
            );
            crate::lib::ostream::print_str(crate::imports::cerr.p(), $text_2.p());
            crate::imports::abort();
        }
    };
}
pub(crate) use check;

// Integer division, rounding up.
macro_rules! div_ceil {
    ($x:expr) => {
        $x.wrapping_sub(1) / crate::src::bigint::bigint::DIGIT_BITS as u32 + 1
    };
}
pub(crate) use div_ceil;

// Clang supports this since 3.9, GCC since 4.x.

// Integer division, rounding up.

/// The thresholds between schoolbook algorithms and the next best alternative
/// are very clear-cut on all platforms.
pub const KARATSUBA_THRESHOLD: u32 = 34;

pub const BURNIKEL_THRESHOLD: u32 = 57;

pub const NEWTON_INVERSION_THRESHOLD: u32 = 25;

/// On x64, Toom and Karatsuba have very similar performance between about
/// 200-400 digits; on ia32, Toom tends to win for more than about 200.
pub const TOOM_THRESHOLD: u32 = 210;

/// 64-bit platform.
pub const FFT_THRESHOLD: u32 = 720;

pub const FFT_INNER_THRESHOLD: u32 = 200;

/// Burnikel and Barrett take turns at winning between 9K-13K digits, above
/// that Barrett is a solid choice.
pub const BARRETT_THRESHOLD: u32 = 13000;

pub const TO_STRING_FAST_THRESHOLD: u32 = 23;

pub const FROM_STRING_LARGE_THRESHOLD: u32 = 25;

// See comment at {MAX_CACHED_MOD_DIVISOR_SIZE}.
const _: () = assert!(Processor::MAX_CACHED_MOD_DIVISOR_SIZE < 2 * KARATSUBA_THRESHOLD);

// Support for parsing BigInts from Strings, using an Accumulator object
// for intermediate state.

/// A minimal subset of std::vector, backed by the {Platform}'s allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowableDigitsVector {
    pub data: Ptr<usize>,
    pub end: Ptr<usize>,
    pub capacity: Ptr<usize>,
    pub platform: Ptr<Platform>,
}

impl GrowableDigitsVector {
    #[inline]
    pub unsafe fn new(platform: Ptr<Platform>) -> Self {
        Self { data: Ptr::null(), end: Ptr::null(), capacity: Ptr::null(), platform }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.data.is_null() {
            self.platform.free(self.data);
        }
    }

    #[inline]
    pub unsafe fn init(&self, capacity: usize) {
        rt::dcheck!(self.capacity.is_null()); // Only call Init() once.
        self.m().end = self.platform.allocate(capacity);
        self.m().data = self.end;
        self.m().capacity = self.data.add(capacity);
    }

    #[inline]
    pub unsafe fn push_back(&self, value: usize) {
        if self.end == self.capacity {
            // Grow by 2x.
            let capacity = rt::ptr_diff(self.capacity, self.data) as usize;
            let new_data = self.platform.allocate(2usize.wrapping_mul(capacity));
            rt::memcpy(
                new_data.cast::<rt::c_void>(),
                self.data.cast::<rt::c_void>(),
                capacity.wrapping_mul(size_of::<usize>()),
            );
            self.platform.free(self.data);
            self.m().data = new_data;
            self.m().capacity = self.data.add(2usize.wrapping_mul(capacity));
            self.m().end = self.data.add(capacity);
        }
        let v = self.end;
        self.m().end = v.add(1);
        *v.m() = value;
    }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.end == self.data }

    #[inline]
    pub unsafe fn size(&self) -> usize { rt::ptr_diff(self.end, self.data) as usize }

    #[inline]
    pub unsafe fn index(&self, i: usize) -> usize { *self.data.add(i) }

    #[inline]
    pub unsafe fn back(&self) -> usize { *self.end.sub(1) }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<usize> { self.data }
}

/// A container object for all metadata required for parsing a BigInt from
/// a string.
/// Aggressively optimized not to waste instructions for small cases, while
/// also scaling transparently to huge cases.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FromStringAccumulator {
    pub stack_parts: [usize; FromStringAccumulator::STACK_PARTS as usize],
    pub heap_parts: GrowableDigitsVector,
    pub max_multiplier: usize,
    pub last_multiplier: usize,
    pub max_digits: u32,
    pub result: FromStringAccumulatorResult,
    pub stack_parts_used: u32,
    pub inline_everything: bool,
    pub radix: u8,
}

impl FromStringAccumulator {
    #[inline]
    pub unsafe fn destroy(&self) { self.heap_parts.destroy(); }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FromStringAccumulatorResult {
    Ok,
    MaxSizeExceeded,
}

impl FromStringAccumulator {
    /// Step 1: Create a FromStringAccumulator instance. For best performance,
    /// stack allocation is recommended.
    /// {max_digits} is only used for refusing to grow beyond a given size
    /// (see "Step 2" below). It does not cause pre-allocation, so feel free to
    /// specify a large maximum.
    /// TODO(jkummerow): The limit applies to the number of intermediate chunks,
    /// whereas the final result will be slightly smaller (depending on {radix}).
    /// So for sufficiently large N, setting max_digits=N here will not actually
    /// allow parsing BigInts with N digits. We can fix that if/when anyone cares.
    #[inline]
    pub unsafe fn new(max_digits: u32, platform: Ptr<Platform>) -> Self {
        Self {
            stack_parts: rt::room!([usize; 8]),
            heap_parts: GrowableDigitsVector::new(platform),
            max_multiplier: 0,
            last_multiplier: 0,
            max_digits: max_digits.max(Self::STACK_PARTS),
            result: FromStringAccumulatorResult::Ok,
            stack_parts_used: 0,
            inline_everything: false,
            radix: 0,
        }
    }

    /// Step 3: Check if a result is available, and determine its required
    /// allocation size (guaranteed to be <= max_digits passed to the constructor).
    #[inline]
    pub unsafe fn result(&self) -> FromStringAccumulatorResult { self.result }

    #[inline]
    pub unsafe fn result_length(&self) -> u32 { self.stack_parts_used.max(self.heap_parts.size() as u32) }

    // Step 4: Use BigIntProcessor::from_string() to retrieve the result into an
    // {RWDigits} struct allocated for the size returned by step 3.

    /// Users may wish to align when to use stack or heap memory.
    pub const STACK_PARTS: u32 = 8;
}

impl rt::Destroy for FromStringAccumulator {
    #[inline(always)]
    unsafe fn destroy(this: *mut FromStringAccumulator) { FromStringAccumulator::destroy(&*this) }
}

// Clang supports this since 3.9, GCC since 5.x.

/// Numerical value of the first 127 ASCII characters, using 255 as sentinel
/// for "invalid".
pub static CHAR_VALUE: rt::Const<[u8; 128]> = rt::Const::new([
    255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
    255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
    255, 255, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 255, 255, 255, 255, 255, 255, 255, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
    20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 255, 255, 255, 255, 255, 255, 10, 11, 12, 13, 14,
    15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 255, 255, 255, 255, 255,
]);

/// A space- and time-efficient way to map {2,4,8,16,32} to {1,2,3,4,5}.
pub static CHAR_BITS: rt::Const<[u8; 9]> = rt::Const::new([1, 2, 3, 0, 4, 0, 0, 0, 5]);

impl FromStringAccumulator {
    #[inline(always)]
    pub unsafe fn parse_power_two(&self, mut current: Ptr<i8>, end: Ptr<i8>, radix: usize) -> Ptr<i8> {
        self.m().radix = radix as u8;
        let char_bits = *CHAR_BITS.p().cast::<u8>().add(radix >> 2) as i32;
        let mut bits_left: i32 = 0;
        let mut done = false;
        loop {
            let mut part: usize = 0;
            bits_left = DIGIT_BITS;
            loop {
                let mut d: usize = 0; // Numeric value of the current character {c}.
                let c = *current as u32;
                if c > 127 || {
                    d = *CHAR_VALUE.p().cast::<u8>().offset(c as isize) as usize;
                    d
                } >= radix
                {
                    done = true;
                    break;
                }
                if bits_left < char_bits {
                    break;
                }
                bits_left -= char_bits;
                part = part.wrapping_shl(char_bits as u32) | d;
                current = current.add(1);
                if current == end {
                    done = true;
                    break;
                }
            }
            if !self.add_part(part) {
                return current;
            }
            if done {
                break;
            }
        }
        // We use the unused {last_multiplier} field to
        // communicate how many bits are unused in the last part.
        self.m().last_multiplier = bits_left as usize;
        current
    }

    /// Step 2: Call this method to read all characters.
    /// {CharIt} should be a forward iterator and
    /// std::iterator_traits<CharIt>::value_type shall be a character type, such as
    /// uint8_t or uint16_t. {end} should be one past the last character (i.e.
    /// {start == end} would indicate an empty string). Returns the current
    /// position when an invalid character is encountered.
    #[inline(always)]
    pub unsafe fn parse(&self, start: Ptr<i8>, end: Ptr<i8>, radix: usize) -> Ptr<i8> {
        // DCHECK(2 <= radix && radix <= 36);
        let mut current = start;
        // The max supported radix is 36, and Math.log2(36) == 5.169..., so we
        // need at most 5.17 bits per char.
        // DCHECK(end >= start);
        self.m().inline_everything = rt::ptr_diff(end, start) as u32 <= INLINE_THRESHOLD;
        if !self.inline_everything && (radix & radix.wrapping_sub(1)) == 0 {
            return self.parse_power_two(start, end, radix);
        }
        let mut done = false;
        loop {
            let mut multiplier: usize = 1;
            let mut part: usize = 0;
            loop {
                let mut d: usize = 0; // Numeric value of the current character {c}.
                let c = *current as u32;
                if c > 127 || {
                    d = *CHAR_VALUE.p().cast::<u8>().offset(c as isize) as usize;
                    d
                } >= radix
                {
                    done = true;
                    break;
                }
                let mut new_multiplier: usize = 0;
                if rt::mul_overflow(multiplier, radix, new_multiplier.p()) {
                    break;
                }
                multiplier = new_multiplier;
                part = part.wrapping_mul(radix).wrapping_add(d);
                current = current.add(1);
                if current == end {
                    done = true;
                    break;
                }
            }
            if !self.add_part_with_part(multiplier, part, done) {
                return current;
            }
            if done {
                break;
            }
        }
        current
    }

    #[inline(always)]
    pub unsafe fn parse_power_two_str(&self, mut current: Ptr<u8>, end: Ptr<u8>, radix: usize) -> Ptr<u8> {
        self.m().radix = radix as u8;
        let char_bits = *CHAR_BITS.p().cast::<u8>().add(radix >> 2) as i32;
        let mut bits_left: i32 = 0;
        let mut done = false;
        loop {
            let mut part: usize = 0;
            bits_left = DIGIT_BITS;
            loop {
                let mut d: usize = 0; // Numeric value of the current character {c}.
                let c = *current as u32;
                if c > 127 || {
                    d = *CHAR_VALUE.p().cast::<u8>().offset(c as isize) as usize;
                    d
                } >= radix
                {
                    done = true;
                    break;
                }
                if bits_left < char_bits {
                    break;
                }
                bits_left -= char_bits;
                part = part.wrapping_shl(char_bits as u32) | d;
                current = current.add(1);
                if current == end {
                    done = true;
                    break;
                }
            }
            if !self.add_part(part) {
                return current;
            }
            if done {
                break;
            }
        }
        // We use the unused {last_multiplier} field to
        // communicate how many bits are unused in the last part.
        self.m().last_multiplier = bits_left as usize;
        current
    }

    #[inline(always)]
    pub unsafe fn parse_power_two_u16(&self, mut current: Ptr<u16>, end: Ptr<u16>, radix: usize) -> Ptr<u16> {
        self.m().radix = radix as u8;
        let char_bits = *CHAR_BITS.p().cast::<u8>().add(radix >> 2) as i32;
        let mut bits_left: i32 = 0;
        let mut done = false;
        loop {
            let mut part: usize = 0;
            bits_left = DIGIT_BITS;
            loop {
                let mut d: usize = 0; // Numeric value of the current character {c}.
                let c = *current as u32;
                if c > 127 || {
                    d = *CHAR_VALUE.p().cast::<u8>().offset(c as isize) as usize;
                    d
                } >= radix
                {
                    done = true;
                    break;
                }
                if bits_left < char_bits {
                    break;
                }
                bits_left -= char_bits;
                part = part.wrapping_shl(char_bits as u32) | d;
                current = current.add(1);
                if current == end {
                    done = true;
                    break;
                }
            }
            if !self.add_part(part) {
                return current;
            }
            if done {
                break;
            }
        }
        // We use the unused {last_multiplier} field to
        // communicate how many bits are unused in the last part.
        self.m().last_multiplier = bits_left as usize;
        current
    }

    #[inline(always)]
    pub unsafe fn parse_str(&self, start: Ptr<u8>, end: Ptr<u8>, radix: usize) -> Ptr<u8> {
        // DCHECK(2 <= radix && radix <= 36);
        let mut current = start;
        // The max supported radix is 36, and Math.log2(36) == 5.169..., so we
        // need at most 5.17 bits per char.
        // DCHECK(end >= start);
        self.m().inline_everything = rt::ptr_diff(end, start) as u32 <= INLINE_THRESHOLD;
        if !self.inline_everything && (radix & radix.wrapping_sub(1)) == 0 {
            return self.parse_power_two_str(start, end, radix);
        }
        let mut done = false;
        loop {
            let mut multiplier: usize = 1;
            let mut part: usize = 0;
            loop {
                let mut d: usize = 0; // Numeric value of the current character {c}.
                let c = *current as u32;
                if c > 127 || {
                    d = *CHAR_VALUE.p().cast::<u8>().offset(c as isize) as usize;
                    d
                } >= radix
                {
                    done = true;
                    break;
                }
                let mut new_multiplier: usize = 0;
                if rt::mul_overflow(multiplier, radix, new_multiplier.p()) {
                    break;
                }
                multiplier = new_multiplier;
                part = part.wrapping_mul(radix).wrapping_add(d);
                current = current.add(1);
                if current == end {
                    done = true;
                    break;
                }
            }
            if !self.add_part_with_part(multiplier, part, done) {
                return current;
            }
            if done {
                break;
            }
        }
        current
    }

    #[inline(always)]
    pub unsafe fn parse_u16(&self, start: Ptr<u16>, end: Ptr<u16>, radix: usize) -> Ptr<u16> {
        // DCHECK(2 <= radix && radix <= 36);
        let mut current = start;
        // The max supported radix is 36, and Math.log2(36) == 5.169..., so we
        // need at most 5.17 bits per char.
        // DCHECK(end >= start);
        self.m().inline_everything = rt::ptr_diff(end, start) as u32 <= INLINE_THRESHOLD;
        if !self.inline_everything && (radix & radix.wrapping_sub(1)) == 0 {
            return self.parse_power_two_u16(start, end, radix);
        }
        let mut done = false;
        loop {
            let mut multiplier: usize = 1;
            let mut part: usize = 0;
            loop {
                let mut d: usize = 0; // Numeric value of the current character {c}.
                let c = *current as u32;
                if c > 127 || {
                    d = *CHAR_VALUE.p().cast::<u8>().offset(c as isize) as usize;
                    d
                } >= radix
                {
                    done = true;
                    break;
                }
                let mut new_multiplier: usize = 0;
                if rt::mul_overflow(multiplier, radix, new_multiplier.p()) {
                    break;
                }
                multiplier = new_multiplier;
                part = part.wrapping_mul(radix).wrapping_add(d);
                current = current.add(1);
                if current == end {
                    done = true;
                    break;
                }
            }
            if !self.add_part_with_part(multiplier, part, done) {
                return current;
            }
            if done {
                break;
            }
        }
        current
    }
}

rt::forward!(FromStringAccumulator as Parse<u8, Ptr<u8>>: parse(&self, start: Ptr<u8>, end: Ptr<u8>, radix: usize) -> Ptr<u8> = Self::parse_str);
rt::forward!(FromStringAccumulator as Parse<u16, Ptr<u16>>: parse(&self, start: Ptr<u16>, end: Ptr<u16>, radix: usize) -> Ptr<u16> = Self::parse_u16);

/// The max supported radix is 36, and Math.log2(36) == 5.169..., so we
/// need at most 5.17 bits per char.
pub const INLINE_THRESHOLD: u32 = FromStringAccumulator::STACK_PARTS * DIGIT_BITS as u32 * 100 / 517;

impl FromStringAccumulator {
    #[inline(always)]
    pub unsafe fn add_part_with_part(&self, multiplier: usize, part: usize, is_last: bool) -> bool {
        if self.inline_everything {
            // Inlined version of {multiply_single}.
            let mut carry = part;
            let mut high: usize = 0;
            let mut i: u32 = 0;
            while i < self.stack_parts_used {
                let mut result =
                    (*self.stack_parts.p().cast::<usize>().offset(i as isize) as u128).wrapping_mul(multiplier as u128);
                let new_high = (result >> DIGIT_BITS) as usize;
                let low = result as usize;
                result = (low as u128).wrapping_add(high as u128).wrapping_add(carry as u128);
                carry = (result >> DIGIT_BITS) as usize;
                *self.stack_parts.p().cast::<usize>().offset(i as isize).m() = result as usize;
                high = new_high;
                i += 1;
            }
            high = high.wrapping_add(carry);
            if high != 0 {
                let v = self.stack_parts_used;
                self.m().stack_parts_used = v.wrapping_add(1);
                *self.stack_parts.p().cast::<usize>().offset(v as isize).m() = high;
            }
            rt::dcheck!(self.stack_parts_used <= Self::STACK_PARTS);
            return true;
        }
        if is_last {
            self.m().last_multiplier = multiplier;
        } else {
            rt::dcheck!(self.max_multiplier == 0 || self.max_multiplier == multiplier);
            self.m().max_multiplier = multiplier;
        }
        self.add_part(part)
    }

    #[inline(always)]
    pub unsafe fn add_part(&self, part: usize) -> bool {
        if self.stack_parts_used < Self::STACK_PARTS {
            let v = self.stack_parts_used;
            self.m().stack_parts_used = v.wrapping_add(1);
            *self.stack_parts.p().cast::<usize>().offset(v as isize).m() = part;
            return true;
        }
        if self.heap_parts.size() == 0 {
            // Initialize heap storage. Copy the stack part to make things easier later.
            self.heap_parts.init((Self::STACK_PARTS * 2) as usize);
            for i in 0..Self::STACK_PARTS {
                self.heap_parts.push_back(*self.stack_parts.p().cast::<usize>().offset(i as isize));
            }
        }
        if self.heap_parts.size() as u32 >= self.max_digits {
            self.m().result = FromStringAccumulatorResult::MaxSizeExceeded;
            return false;
        }
        self.heap_parts.push_back(part);
        true
    }
}

// Inlineable internal helpers.

/// Different environments disagree on how 64-bit uintptr_t and uint64_t are
/// defined, so we have to use templates to be generic.
#[inline]
pub unsafe fn count_leading_zeros(value: usize) -> i32 { value.leading_zeros() as i32 }

#[inline]
pub unsafe fn count_leading_zeros_u32(value: u32) -> i32 { value.leading_zeros() as i32 }

#[inline]
pub unsafe fn bit_length(n: i32) -> i32 { 32i32.wrapping_sub(count_leading_zeros_u32(n as u32)) }

pub const HALF_DIGIT_BITS: i32 = DIGIT_BITS / 2;

pub const HALF_DIGIT_BASE: usize = 1 << HALF_DIGIT_BITS;

pub const HALF_DIGIT_MASK: usize = HALF_DIGIT_BASE - 1;

#[inline]
pub unsafe fn digit_ismax(x: usize) -> bool { !x == 0 }

/// {carry} will be set to 0 or 1.
#[inline]
pub unsafe fn digit_add2(a: usize, b: usize, carry: Ptr<usize>) -> usize {
    let result = (a as u128).wrapping_add(b as u128);
    *carry.m() = (result >> DIGIT_BITS) as usize;
    result as usize
}

/// This compiles to slightly better machine code than repeated invocations
/// of {digit_add2}.
#[inline]
pub unsafe fn digit_add3(a: usize, b: usize, c: usize, carry: Ptr<usize>) -> usize {
    let result = (a as u128).wrapping_add(b as u128).wrapping_add(c as u128);
    *carry.m() = (result >> DIGIT_BITS) as usize;
    result as usize
}

/// {borrow} will be set to 0 or 1.
#[inline]
pub unsafe fn digit_sub(a: usize, b: usize, borrow: Ptr<usize>) -> usize {
    let result = (a as u128).wrapping_sub(b as u128);
    *borrow.m() = ((result >> DIGIT_BITS) & 1) as usize;
    result as usize
}

/// {borrow_out} will be set to 0 or 1.
#[inline]
pub unsafe fn digit_sub2(a: usize, b: usize, borrow_in: usize, borrow_out: Ptr<usize>) -> usize {
    let subtrahend = (b as u128).wrapping_add(borrow_in as u128);
    let result = (a as u128).wrapping_sub(subtrahend);
    *borrow_out.m() = ((result >> DIGIT_BITS) & 1) as usize;
    result as usize
}

/// Returns the low half of the result. High half is in {high}.
#[inline]
pub unsafe fn digit_mul(a: usize, b: usize, high: Ptr<usize>) -> usize {
    let result = (a as u128).wrapping_mul(b as u128);
    *high.m() = (result >> DIGIT_BITS) as usize;
    result as usize
}

/// Returns the quotient.
/// quotient = (high << DIGIT_BITS + low - remainder) / divisor
#[inline]
pub unsafe fn digit_div(high: usize, low: usize, divisor: usize, remainder: *mut usize) -> usize {
    rt::div_wide(high, low, divisor, remainder)
}

#[inline]
pub unsafe fn greater_than_or_equal(a: Digits, b: Digits) -> bool { compare(a, b) >= 0 }

// Inlineable implementations of public functions.

#[inline]
pub unsafe fn compare_no_normalize(a: Digits, b: Digits) -> i32 {
    rt::dcheck!(a.len() < 2147483647 && b.len() < 2147483647);
    let diff = a.len().wrapping_sub(b.len()) as i32;
    if diff != 0 {
        return diff;
    }
    let mut i = a.len().wrapping_sub(1) as i32;
    while i >= 0 && a.index(i as u32) == b.index(i as u32) {
        i -= 1;
    }
    if i < 0 {
        return 0;
    }
    if a.index(i as u32) > b.index(i as u32) { 1 } else { -1 }
}

// These are the operations that this library supports.
// The signatures follow the convention:
//
//   void Operation(RWDigits results, Digits inputs);
//
// You must preallocate the result; use the respective {OperationResultLength}
// function to determine its minimum required length. The actual result may
// be smaller, so you should call result.normalize() on the result.
//
// The operations are divided into two groups: "fast" (O(n) with small
// coefficient) operations are exposed directly as free functions, "slow"
// operations are split into a free function handling simple cases and
// a method on a {Processor} object for larger cases, which provides
// support for interrupting execution via the {Platform}'s {interrupt_requested}
// mechanism when it takes too long. These functions return a {Status} value.

/// Returns r such that r < 0 if A < B; r > 0 if A > B; r == 0 if A == B.
#[inline]
pub unsafe fn compare(a: Digits, b: Digits) -> i32 {
    a.normalize();
    b.normalize();
    compare_no_normalize(a, b)
}

// Z := X + Y. Returns Z's top digit.
#[inline(always)]
pub unsafe fn add_digits_(Z: RWDigits, X: Digits, Y: Digits) -> usize {
    let (X, Y) = if X.len < Y.len { (Y, X) } else { (X, Y) };
    let (z, x) = (at(Z.base.digits), at(X.digits));
    let (xn, yn, zn) = (X.len as usize, Y.len as usize, Z.base.len as usize);
    let (mut carry, mut top) = add_digits(z, x, at(Y.digits), yn);
    let mut i = yn;
    while i < xn {
        (top, carry) = get(x, i).overflowing_add(carry as usize);
        set(z, i, top);
        i = i.wrapping_add(1);
    }
    if i < zn {
        top = carry as usize;
        set(z, i, top);
        top = clear_rest(z, i.wrapping_add(1), zn, top);
    }
    top
}

// Z := X - Y, where X is not less. Returns Z's top digit.
#[inline(always)]
pub unsafe fn subtract_digits_(Z: RWDigits, X: Digits, Y: Digits) -> usize {
    let (z, x) = (at(Z.base.digits), at(X.digits));
    let (xn, yn) = (X.len as usize, Y.len as usize);
    let (mut borrow, mut top) = subtract_digits(z, x, at(Y.digits), yn);
    let mut i = yn;
    while i < xn {
        (top, borrow) = get(x, i).overflowing_sub(borrow as usize);
        set(z, i, top);
        i = i.wrapping_add(1);
    }
    clear_rest(z, xn, Z.base.len as usize, top)
}

#[inline]
pub unsafe fn subtract_with_normalization(z: RWDigits, x: Digits, y: Digits) {
    x.normalize();
    y.normalize();
    subtract_digits_(z, x, y);
}

/// Addition of signed integers. Returns true if the result is negative.
#[inline]
pub unsafe fn add_signed(z: RWDigits, x: Digits, x_negative: bool, y: Digits, y_negative: bool) -> bool {
    if x_negative == y_negative {
        add_digits_(z, x, y);
        return x_negative;
    }
    x.normalize();
    y.normalize();
    if compare_no_normalize(x, y) >= 0 {
        subtract_digits_(z, x, y);
        return x_negative;
    }
    subtract_digits_(z, y, x);
    !x_negative
}

/// Subtraction of signed integers. Returns true if the result is negative.
#[inline]
pub unsafe fn subtract_signed(z: RWDigits, x: Digits, x_negative: bool, y: Digits, y_negative: bool) -> bool {
    if x_negative != y_negative {
        add_digits_(z, x, y);
        return x_negative;
    }
    x.normalize();
    y.normalize();
    if compare_no_normalize(x, y) >= 0 {
        subtract_digits_(z, x, y);
        return x_negative;
    }
    subtract_digits_(z, y, x);
    !x_negative
}

/// Z := X + 1
#[inline]
pub unsafe fn add_one(z: RWDigits, x: Digits) {
    let mut carry: usize = 1;
    let mut i: u32 = 0;
    while carry > 0 && i < x.len() {
        let a = digit_add2(x.index(i), carry, carry.p());
        Ptr::to(&mut z.index(i)).assign(a);
        i += 1;
    }
    if carry > 0 {
        Ptr::to(&mut z.index(i)).assign(carry);
        i = i.wrapping_add(1);
    }
    while i < x.len() {
        Ptr::to(&mut z.index(i)).assign(x.index(i));
        i += 1;
    }
    while i < z.len() {
        Ptr::to(&mut z.index(i)).assign(0);
        i += 1;
    }
}

/// Z := X - 1
#[inline]
pub unsafe fn subtract_one(z: RWDigits, x: Digits) {
    let mut borrow: usize = 1;
    let mut i: u32 = 0;
    while borrow > 0 {
        let a = digit_sub(x.index(i), borrow, borrow.p());
        Ptr::to(&mut z.index(i)).assign(a);
        i = i.wrapping_add(1);
    }
    while i < x.len() {
        Ptr::to(&mut z.index(i)).assign(x.index(i));
        i += 1;
    }
    while i < z.len() {
        Ptr::to(&mut z.index(i)).assign(0);
        i += 1;
    }
}

/// X += y.
#[inline]
pub unsafe fn add(x: RWDigits, y: usize) {
    let mut carry = y;
    let mut i: u32 = 0;
    loop {
        let a = digit_add2(Ptr::to(&mut x.index(i)).to_usize(), carry, carry.p());
        Ptr::to(&mut x.index(i)).assign(a);
        i = i.wrapping_add(1);
        if carry == 0 {
            break;
        }
    }
}

/// X -= y.
#[inline]
pub unsafe fn subtract(x: RWDigits, y: usize) {
    let mut borrow = y;
    let mut i: u32 = 0;
    loop {
        let a = digit_sub(Ptr::to(&mut x.index(i)).to_usize(), borrow, borrow.p());
        Ptr::to(&mut x.index(i)).assign(a);
        i = i.wrapping_add(1);
        if borrow == 0 {
            break;
        }
    }
}

// Z += X. Returns the "carry" (0 or 1) after adding all of X's digits.
#[inline]
pub unsafe fn inplace_add_and_return_carry(Z: RWDigits, X: Digits) -> usize {
    add_digits(at(Z.base.digits), at(Z.base.digits), at(X.digits), X.len as usize).0 as usize
}

// Z -= X. Returns the "borrow" (0 or 1) after subtracting all of X's digits.
#[inline]
pub unsafe fn inplace_sub_and_return_borrow(Z: RWDigits, X: Digits) -> usize {
    subtract_digits(at(Z.base.digits), at(Z.base.digits), at(X.digits), X.len as usize).0 as usize
}

// These add exactly Y's digits to the matching digits in X, storing the
// result in (part of) Z, and return the carry/borrow.
#[inline]
pub unsafe fn add_and_return_carry(Z: RWDigits, X: Digits, Y: Digits) -> usize {
    add_digits(at(Z.base.digits), at(X.digits), at(Y.digits), Y.len as usize).0 as usize
}

#[inline]
pub unsafe fn subtract_and_return_borrow(Z: RWDigits, X: Digits, Y: Digits) -> usize {
    subtract_digits(at(Z.base.digits), at(X.digits), at(Y.digits), Y.len as usize).0 as usize
}

// Z := X * y, where y is a single digit. Returns Z's top digit.
#[inline]
pub unsafe fn multiply_single(Z: RWDigits, X: Digits, y: usize) -> usize {
    let (z, n) = (at(Z.base.digits), X.len as usize);
    let top = multiply_by_1::<false>(z, at(X.digits), n, y);
    clear_rest(z, n.wrapping_add(1), Z.base.len as usize, top)
}

// Z := X * Y. Returns Z's top digit. Takes the digits of Y in blocks of four: what is left over of the sum are four digits then, which stay in registers.
#[inline]
pub unsafe fn multiply_schoolbook(Z: RWDigits, X: Digits, Y: Digits) -> usize {
    let (z, x, y) = (at(Z.base.digits), at(X.digits), at(Y.digits));
    let (xn, yn) = (X.len as usize, Y.len as usize);
    let top = if xn == 4 && yn == 4 {
        multiply_4_by_4(z, x, y)
    } else if yn >= 2 {
        multiply_blocks(z, x, xn, y, yn)
    } else if yn == 1 {
        multiply_by_1::<false>(z, x, xn, get(y, 0))
    } else {
        0
    };
    let used = if yn == 0 { 0 } else { xn.wrapping_add(yn) };
    clear_rest(z, used, Z.base.len as usize, top)
}

// For the needs of {CachedMod}, computes product digits in columns
// [start_position, X.len() + Y.len()). Lower columns are skipped, so
// inbound carries are dropped and the result is approximate: the
// accumulated error is bounded by 2 * B^(start_position + 1).
#[inline(always)]
pub unsafe fn multiply_special_high(Z: RWDigits, X: Digits, Y: Digits, start_position: u32) {
    let (z, xn, yn) = (at(Z.base.digits), X.len as usize, Y.len as usize);
    let end = xn.wrapping_add(yn).wrapping_sub(1);
    let top = multiply_columns(z, at(X.digits), xn, at(Y.digits), yn, start_position as usize, end);
    set(z, end, top);
}

// For the needs of {CachedMod}, computes only the low Z.len() digits of X*Y.
#[inline(always)]
pub unsafe fn multiply_special_low(Z: RWDigits, X: Digits, Y: Digits) {
    multiply_columns(
        at(Z.base.digits),
        at(X.digits),
        X.len as usize,
        at(Y.digits),
        Y.len as usize,
        0,
        Z.base.len as usize,
    );
}

// "Small" variants of "slow" operations. They return a pair: if they handled
// the given input, <true, Z[Z.len()-1]>; otherwise <false, undefined>.

/// Z := X * Y
#[inline]
pub unsafe fn multiply_small(z: Ptr<RWDigits>, x: Ptr<Digits>, y: Ptr<Digits>) -> pair<bool, usize> {
    // DCHECK(IsDigitNormalized(X));
    // DCHECK(IsDigitNormalized(Y));
    if x.len() == 0 || y.len() == 0 {
        z.clear();
        return pair::<bool, usize>::with_u1_i32(true, 0);
    }
    if x.len() < y.len() {
        swap_mut_digits(x, y);
    }
    if y.len() == 1 {
        let top = multiply_single(*z, *x, y.index(0));
        return pair::with_u1(true, top);
    }
    if y.len() >= KARATSUBA_THRESHOLD {
        return pair::<bool, usize>::with_u1_i32(false, 0);
    }
    let top = multiply_schoolbook(*z, *x, *y);
    pair::with_u1(true, top)
}

/// Computes Q(uotient) and remainder for A/b, such that
/// Q = (A - remainder) / b, with 0 <= remainder < b.
/// Returns Q's top digit.
/// Q may be the same as A for an in-place division.
#[inline]
pub unsafe fn divide_single(q: RWDigits, remainder: Ptr<usize>, a: Digits, b: usize) -> usize {
    rt::dcheck!(b != 0);
    rt::dcheck!(a.len() > 0);
    rt::dcheck!(Digits::len(&q) >= a.len());
    let mut rem: usize = 0;
    let length = a.len();
    let mut top: usize;
    if a.index(length.wrapping_sub(1)) >= b {
        rt::dcheck!(Digits::len(&q) >= a.len());
        let mut i = length.wrapping_sub(1);
        top = digit_div(rem, a.index(i), b, rem.p().raw());
        let a_2 = top;
        Ptr::to(&mut q.index(i)).assign(a_2);
        while {
            let v = i;
            i = v.wrapping_sub(1);
            v
        } > 0
        {
            let a_3 = digit_div(rem, a.index(i), b, rem.p().raw());
            Ptr::to(&mut q.index(i)).assign(a_3);
        }
        let mut j = length;
        while j < q.len() {
            Ptr::to(&mut q.index(j)).assign({
                top = 0;
                0
            });
            j += 1;
        }
    } else {
        rt::dcheck!(Digits::len(&q) >= a.len().wrapping_sub(1));
        rem = a.index(length.wrapping_sub(1));
        top = 0;
        let mut i = length.wrapping_sub(2);
        if i >= 0 {
            top = digit_div(rem, a.index(i), b, rem.p().raw());
            let a_2 = top;
            Ptr::to(&mut q.index(i)).assign(a_2);
            while {
                let v = i;
                i = v.wrapping_sub(1);
                v
            } > 0
            {
                let a_3 = digit_div(rem, a.index(i), b, rem.p().raw());
                Ptr::to(&mut q.index(i)).assign(a_3);
            }
        }
        let mut j = length.wrapping_sub(1);
        while j < q.len() {
            Ptr::to(&mut q.index(j)).assign({
                top = 0;
                0
            });
            j += 1;
        }
    }
    *remainder.m() = rem;
    top
}

#[inline]
pub unsafe fn mod_single(a: Digits, b: usize) -> usize {
    rt::dcheck!(b != 0);
    rt::dcheck!(a.len() > 0);
    let mut rem: usize = 0;
    let length = a.len();
    if a.index(length.wrapping_sub(1)) >= b {
        let mut i = length;
        while {
            let v = i;
            i = v.wrapping_sub(1);
            v
        } > 0
        {
            digit_div(rem, a.index(i), b, rem.p().raw());
        }
    } else {
        rem = a.index(length.wrapping_sub(1));
        let mut i = length.wrapping_sub(1);
        while {
            let v = i;
            i = v.wrapping_sub(1);
            v
        } > 0
        {
            digit_div(rem, a.index(i), b, rem.p().raw());
        }
    }
    rem
}

/// Q := A / B
#[inline]
pub unsafe fn divide_small(q: Ptr<RWDigits>, a: Digits, b: Ptr<Digits>) -> pair<bool, usize> {
    // DCHECK(IsDigitNormalized(A));
    // DCHECK(IsDigitNormalized(B));
    rt::dcheck!(b.len() > 0);
    let cmp = compare_no_normalize(a, *b);
    if cmp < 0 {
        q.clear();
        return pair::<bool, usize>::with_u1_i32(true, 0);
    }
    if cmp == 0 {
        let mut top: usize = 1;
        Ptr::to(&mut q.index(0)).assign(1);
        let mut i: u32 = 1;
        while i < q.len() {
            top = 0;
            Ptr::to(&mut q.index(i)).assign(0);
            i += 1;
        }
        return pair::with_u1(true, top);
    }
    if b.len() == 1 {
        let mut remainder: usize = 0;
        let mut top = divide_single(*q, remainder.p(), a, b.index(0));
        return pair::with_u1(true, top);
    }
    pair::<bool, usize>::with_u1_i32(false, 0)
}

/// R := A % B
#[inline]
pub unsafe fn modulo_small(r: Ptr<RWDigits>, a: Ptr<Digits>, b: Ptr<Digits>) -> pair<bool, usize> {
    // DCHECK(IsDigitNormalized(A));
    // DCHECK(IsDigitNormalized(B));
    rt::dcheck!(b.len() > 0);
    let cmp = compare_no_normalize(*a, *b);
    if cmp < 0 {
        let mut top: usize = 0;
        let mut i: u32 = 0;
        while i < a.len() {
            top = a.index(i);
            let a_2 = top;
            Ptr::to(&mut r.index(i)).assign(a_2);
            i += 1;
        }
        let mut i = a.len();
        while i < r.len() {
            top = 0;
            Ptr::to(&mut r.index(i)).assign(0);
            i += 1;
        }
        return pair::with_u1(true, top);
    }
    if cmp == 0 {
        r.clear();
        return pair::<bool, usize>::with_u1_i32(true, 0);
    }
    if b.len() == 1 {
        let mut top = mod_single(*a, b.index(0));
        Ptr::to(&mut r.index(0)).assign(top);
        let mut i: u32 = 1;
        while i < r.len() {
            top = 0;
            Ptr::to(&mut r.index(i)).assign(0);
            i += 1;
        }
        return pair::with_u1(true, top);
    }
    pair::<bool, usize>::with_u1_i32(false, 0)
}

impl Processor {
    /// Crandall reduction, used by {cached_mod} when the cached divisor is close
    /// enough to a power of the digit base for {c} to be armed.
    #[inline(always)]
    pub unsafe fn cached_mod_fold(this: *mut Self, R: *mut RWDigits, A: *mut Digits, c: usize) -> usize {
        let B = *Self::get_cached_divisor_raw(this);
        let (r, a, b) = (at((*R).base.digits), at((*A).digits), at(B.digits));
        // A is always at least n digits: the only caller is {BigIntModulusImpl},
        // which returns early when |x| < |y|.
        let (n, a_len) = (B.len as usize, (*A).len as usize);
        let mut over = if n == 4 && a_len & 3 == 0 {
            fold_4_digits(r, a, a_len == 8, b, c)
        } else {
            fold_digits(r, a, a_len, n, c)
        };
        while over != 0 || !less(r, b, n) {
            over = over.wrapping_sub(subtract_digits(r, r, b, n).0 as usize);
        }
        get(r, n.wrapping_sub(1))
    }

    #[inline(always)]
    pub unsafe fn cached_mod(&self, r: Ptr<RWDigits>, a: Ptr<Digits>) -> usize {
        let c = self.get_cached_mod_fold_factor();
        if c != 0 {
            // A fold-armed divisor leaves {cached_inverse} allocated but stale; this
            // path never reads it.
            return Self::cached_mod_fold(self.p().raw(), r.raw(), a.raw(), c);
        }
        let b = self.get_cached_divisor();
        let inv = self.get_cached_inverse();
        let n = b.len();
        rt::dcheck!(n >= 2);
        rt::dcheck!(n <= a.len() && a.len() <= 2u32.wrapping_mul(n));
        rt::dcheck!(inv.len() == n.wrapping_add(1));
        rt::dcheck!(Digits::len(&*r) == n);
        let scratch_space = a.len().wrapping_add(inv.len());
        // We rely on {cached_mod_make_inverse} having allocated the scratch space,
        // and on that scratch space being big enough for our needs:
        // Since A.len() <= 2*n and inv.len == n+1, scratch_space == 3n + 1,
        // and {n} is capped by the max cached divisor size.
        const { assert!(Self::SMALL_SCRATCH_SIZE >= Self::MAX_CACHED_MOD_DIVISOR_SIZE * 3 + 1) };
        let scratch = self.get_small_scratch_no_check();
        scratch.set_len(scratch_space);
        // Perform multiplication with inverse to get an estimated quotient.
        // Q lives at offset 2n; only columns [2n - 2, ...) are needed to
        // recover it. The two skipped columns of carry leave Q at most 1
        // below the true quotient; the correction loop further down recovers
        // the off-by-one.
        let start_position: u32 = 2u32.wrapping_mul(n).wrapping_sub(2);
        if a.len() >= inv.len() {
            multiply_special_high(scratch, *a, *inv, start_position);
        } else {
            multiply_special_high(scratch, *inv, *a, start_position);
        }
        let q = scratch.add(2u32.wrapping_mul(n)).base;
        // Perform correction.
        // We don't need to compute the high part of the product because it's
        // identical to A's high part anyway.
        // The length of Q is at least 1 and at most n + 1. The length of B is n.
        let product_low = RWDigits::with_src(scratch, 0, n.wrapping_add(1));
        multiply_special_low(product_low, *b, q);
        let borrow = subtract_and_return_borrow(*r, *a, Digits::with_src(product_low.base, 0, n));
        let an: usize = if a.len() > n { a.index(n) } else { 0 };
        let mut r_high = an.wrapping_sub(Ptr::to(&mut product_low.index(n)).to_usize()).wrapping_sub(borrow);
        if (r_high & (1 << (DIGIT_BITS - 1))) != 0 {
            loop {
                r_high = r_high.wrapping_add(inplace_add_and_return_carry(*r, *b));
                if r_high == 0 {
                    break;
                }
            }
        } else {
            while r_high != 0 || greater_than_or_equal(r.base, *b) {
                r_high = r_high.wrapping_sub(inplace_sub_and_return_borrow(*r, *b));
            }
        }
        Ptr::to(&mut r.index(n.wrapping_sub(1))).to_usize()
    }
}

#[inline]
pub unsafe fn divide_result_length(a: Digits, b: Digits) -> u32 {
    // DCHECK(kAdvancedAlgorithmsEnabledInLibrary);
    // The Barrett division algorithm needs one extra digit for temporary use.
    let barrett_extra_scratch = if b.len() >= BARRETT_THRESHOLD { 1i32 } else { 0i32 } as u32;
    a.len().wrapping_sub(b.len()).wrapping_add(1).wrapping_add(barrett_extra_scratch)
}

/// The bitwise operations assume that negative BigInts are represented as
/// sign+magnitude. Their behavior depends on the sign of the inputs: negative
/// inputs perform an implicit conversion to two's complement representation.
/// Z := X & Y
#[inline]
pub unsafe fn bitwise_and_pos_pos(z: RWDigits, x: Digits, y: Digits) {
    let pairs = x.len().min(y.len());
    rt::dcheck!(Digits::len(&z) >= pairs);
    let mut i: u32 = 0;
    while i < pairs {
        Ptr::to(&mut z.index(i)).assign(x.index(i) & y.index(i));
        i += 1;
    }
    while i < z.len() {
        Ptr::to(&mut z.index(i)).assign(0);
        i += 1;
    }
}

/// Call this for a BigInt x = (magnitude=X, negative=true).
#[inline]
pub unsafe fn bitwise_and_neg_neg(z: RWDigits, x: Digits, y: Digits) {
    // (-x) & (-y) == ~(x-1) & ~(y-1)
    //             == ~((x-1) | (y-1))
    //             == -(((x-1) | (y-1)) + 1)
    let pairs = x.len().min(y.len());
    let mut x_borrow: usize = 1;
    let mut y_borrow: usize = 1;
    let mut i: u32 = 0;
    while i < pairs {
        let a = digit_sub(x.index(i), x_borrow, x_borrow.p()) | digit_sub(y.index(i), y_borrow, y_borrow.p());
        Ptr::to(&mut z.index(i)).assign(a);
        i += 1;
    }
    // (At least) one of the next two loops will perform zero iterations:
    while i < x.len() {
        let a = digit_sub(x.index(i), x_borrow, x_borrow.p());
        Ptr::to(&mut z.index(i)).assign(a);
        i += 1;
    }
    while i < y.len() {
        let a = digit_sub(y.index(i), y_borrow, y_borrow.p());
        Ptr::to(&mut z.index(i)).assign(a);
        i += 1;
    }
    rt::dcheck!(x_borrow == 0);
    rt::dcheck!(y_borrow == 0);
    while i < z.len() {
        Ptr::to(&mut z.index(i)).assign(0);
        i += 1;
    }
    add(z, 1);
}

/// Positive X, negative Y. Callers must swap arguments as needed.
#[inline]
pub unsafe fn bitwise_and_pos_neg(z: RWDigits, x: Digits, y: Digits) {
    // x & (-y) == x & ~(y-1)
    let pairs = x.len().min(y.len());
    let mut borrow: usize = 1;
    let mut i: u32 = 0;
    while i < pairs {
        let a = x.index(i) & !digit_sub(y.index(i), borrow, borrow.p());
        Ptr::to(&mut z.index(i)).assign(a);
        i += 1;
    }
    while i < x.len() {
        Ptr::to(&mut z.index(i)).assign(x.index(i));
        i += 1;
    }
    while i < z.len() {
        Ptr::to(&mut z.index(i)).assign(0);
        i += 1;
    }
}

#[inline]
pub unsafe fn bitwise_or_pos_pos(z: RWDigits, x: Digits, y: Digits) {
    let pairs = x.len().min(y.len());
    let mut i: u32 = 0;
    while i < pairs {
        Ptr::to(&mut z.index(i)).assign(x.index(i) | y.index(i));
        i += 1;
    }
    // (At least) one of the next two loops will perform zero iterations:
    while i < x.len() {
        Ptr::to(&mut z.index(i)).assign(x.index(i));
        i += 1;
    }
    while i < y.len() {
        Ptr::to(&mut z.index(i)).assign(y.index(i));
        i += 1;
    }
    while i < z.len() {
        Ptr::to(&mut z.index(i)).assign(0);
        i += 1;
    }
}

#[inline]
pub unsafe fn bitwise_or_neg_neg(z: RWDigits, x: Digits, y: Digits) {
    // (-x) | (-y) == ~(x-1) | ~(y-1)
    //             == ~((x-1) & (y-1))
    //             == -(((x-1) & (y-1)) + 1)
    let pairs = x.len().min(y.len());
    let mut x_borrow: usize = 1;
    let mut y_borrow: usize = 1;
    let mut i: u32 = 0;
    while i < pairs {
        let a = digit_sub(x.index(i), x_borrow, x_borrow.p()) & digit_sub(y.index(i), y_borrow, y_borrow.p());
        Ptr::to(&mut z.index(i)).assign(a);
        i += 1;
    }
    // Any leftover borrows don't matter, the '&' would drop them anyway.
    while i < z.len() {
        Ptr::to(&mut z.index(i)).assign(0);
        i += 1;
    }
    add(z, 1);
}

#[inline]
pub unsafe fn bitwise_or_pos_neg(z: RWDigits, x: Digits, y: Digits) {
    // x | (-y) == x | ~(y-1) == ~((y-1) &~ x) == -(((y-1) &~ x) + 1)
    let pairs = x.len().min(y.len());
    let mut borrow: usize = 1;
    let mut i: u32 = 0;
    while i < pairs {
        let a = digit_sub(y.index(i), borrow, borrow.p()) & !x.index(i);
        Ptr::to(&mut z.index(i)).assign(a);
        i += 1;
    }
    while i < y.len() {
        let a = digit_sub(y.index(i), borrow, borrow.p());
        Ptr::to(&mut z.index(i)).assign(a);
        i += 1;
    }
    rt::dcheck!(borrow == 0);
    while i < z.len() {
        Ptr::to(&mut z.index(i)).assign(0);
        i += 1;
    }
    add(z, 1);
}

#[inline]
pub unsafe fn bitwise_xor_pos_pos(z: RWDigits, mut x: Digits, mut y: Digits) {
    let mut pairs = x.len();
    if y.len() < x.len() {
        swap_mut_digits(x.p(), y.p());
        pairs = x.len();
    }
    rt::dcheck!(x.len() <= y.len());
    let mut i: u32 = 0;
    while i < pairs {
        Ptr::to(&mut z.index(i)).assign(x.index(i) ^ y.index(i));
        i += 1;
    }
    while i < y.len() {
        Ptr::to(&mut z.index(i)).assign(y.index(i));
        i += 1;
    }
    while i < z.len() {
        Ptr::to(&mut z.index(i)).assign(0);
        i += 1;
    }
}

#[inline]
pub unsafe fn bitwise_xor_neg_neg(z: RWDigits, x: Digits, y: Digits) {
    // (-x) ^ (-y) == ~(x-1) ^ ~(y-1) == (x-1) ^ (y-1)
    let pairs = x.len().min(y.len());
    let mut x_borrow: usize = 1;
    let mut y_borrow: usize = 1;
    let mut i: u32 = 0;
    while i < pairs {
        let a = digit_sub(x.index(i), x_borrow, x_borrow.p()) ^ digit_sub(y.index(i), y_borrow, y_borrow.p());
        Ptr::to(&mut z.index(i)).assign(a);
        i += 1;
    }
    // (At least) one of the next two loops will perform zero iterations:
    while i < x.len() {
        let a = digit_sub(x.index(i), x_borrow, x_borrow.p());
        Ptr::to(&mut z.index(i)).assign(a);
        i += 1;
    }
    while i < y.len() {
        let a = digit_sub(y.index(i), y_borrow, y_borrow.p());
        Ptr::to(&mut z.index(i)).assign(a);
        i += 1;
    }
    rt::dcheck!(x_borrow == 0);
    rt::dcheck!(y_borrow == 0);
    while i < z.len() {
        Ptr::to(&mut z.index(i)).assign(0);
        i += 1;
    }
}

#[inline]
pub unsafe fn bitwise_xor_pos_neg(z: RWDigits, x: Digits, y: Digits) {
    // x ^ (-y) == x ^ ~(y-1) == ~(x ^ (y-1)) == -((x ^ (y-1)) + 1)
    let pairs = x.len().min(y.len());
    let mut borrow: usize = 1;
    let mut i: u32 = 0;
    while i < pairs {
        let a = x.index(i) ^ digit_sub(y.index(i), borrow, borrow.p());
        Ptr::to(&mut z.index(i)).assign(a);
        i += 1;
    }
    // (At least) one of the next two loops will perform zero iterations:
    while i < x.len() {
        Ptr::to(&mut z.index(i)).assign(x.index(i));
        i += 1;
    }
    while i < y.len() {
        let a = digit_sub(y.index(i), borrow, borrow.p());
        Ptr::to(&mut z.index(i)).assign(a);
        i += 1;
    }
    rt::dcheck!(borrow == 0);
    while i < z.len() {
        Ptr::to(&mut z.index(i)).assign(0);
        i += 1;
    }
    add(z, 1);
}

#[inline]
pub unsafe fn left_shift(z: RWDigits, x: Digits, shift: usize) {
    let digit_shift = (shift / DIGIT_BITS as usize) as u32;
    let bits_shift = (shift % DIGIT_BITS as usize) as i32;
    let mut i: u32 = 0;
    while i < digit_shift {
        Ptr::to(&mut z.index(i)).assign(0);
        i += 1;
    }
    if bits_shift == 0 {
        while i < x.len().wrapping_add(digit_shift) {
            Ptr::to(&mut z.index(i)).assign(x.index(i.wrapping_sub(digit_shift)));
            i += 1;
        }
        while i < z.len() {
            Ptr::to(&mut z.index(i)).assign(0);
            i += 1;
        }
    } else {
        let mut carry: usize = 0;
        while i < x.len().wrapping_add(digit_shift) {
            let d = x.index(i.wrapping_sub(digit_shift));
            Ptr::to(&mut z.index(i)).assign((d << bits_shift) | carry);
            carry = d >> (DIGIT_BITS - bits_shift);
            i += 1;
        }
        if carry != 0 {
            Ptr::to(&mut z.index(i)).assign(carry);
            i = i.wrapping_add(1);
        }
        while i < z.len() {
            Ptr::to(&mut z.index(i)).assign(0);
            i += 1;
        }
    }
}

#[inline]
pub unsafe fn right_shift(z: RWDigits, x: Digits, shift: usize, state: Ptr<RightShiftState>) {
    let digit_shift = (shift / DIGIT_BITS as usize) as u32;
    let bits_shift = (shift % DIGIT_BITS as usize) as i32;
    let mut i: u32 = 0;
    if bits_shift == 0 {
        while i < x.len().wrapping_sub(digit_shift) {
            Ptr::to(&mut z.index(i)).assign(x.index(i.wrapping_add(digit_shift)));
            i += 1;
        }
    } else {
        let mut carry = x.index(digit_shift) >> bits_shift;
        while i < x.len().wrapping_sub(digit_shift).wrapping_sub(1) {
            let d = x.index(i.wrapping_add(digit_shift).wrapping_add(1));
            Ptr::to(&mut z.index(i)).assign((d << (DIGIT_BITS - bits_shift)) | carry);
            carry = d >> bits_shift;
            i += 1;
        }
        Ptr::to(&mut z.index(i)).assign(carry);
        i = i.wrapping_add(1);
    }
    while i < z.len() {
        Ptr::to(&mut z.index(i)).assign(0);
        i += 1;
    }
    if state.must_round_down {
        // Rounding down (a negative value) means adding one to
        // its absolute value. This cannot overflow.
        add(z, 1);
    }
}

#[inline]
pub unsafe fn right_shift_result_length(x: Digits, x_sign: bool, shift: usize, state: Ptr<RightShiftState>) -> u32 {
    let digit_shift = (shift / DIGIT_BITS as usize) as u32;
    let bits_shift = (shift % DIGIT_BITS as usize) as i32;
    if x.len() <= digit_shift {
        return 0;
    }
    let mut result_length = x.len().wrapping_sub(digit_shift);
    // For negative numbers, round down if any bit was shifted out (so that e.g.
    // -5n >> 1n == -3n and not -2n). Check now whether this will happen and
    // whether it can cause overflow into a new digit.
    let mut must_round_down = false;
    if x_sign {
        let mask: usize = (1usize << bits_shift).wrapping_sub(1);
        if (x.index(digit_shift) & mask) != 0 {
            must_round_down = true;
        } else {
            for i in 0..digit_shift {
                if x.index(i) != 0 {
                    must_round_down = true;
                    break;
                }
            }
        }
    }
    // If bits_shift is non-zero, it frees up bits, preventing overflow.
    if must_round_down && bits_shift == 0 {
        // Overflow cannot happen if the most significant digit has unset bits.
        let rounding_can_overflow = digit_ismax(x.msd());
        if rounding_can_overflow {
            result_length = result_length.wrapping_add(1);
        }
    }
    if !state.is_null() {
        rt::dcheck!(!must_round_down || x_sign);
        state.m().must_round_down = must_round_down;
    }
    result_length
}

/// Z := (least significant n bits of X).
#[inline]
pub unsafe fn truncate_to_n_bits(z: RWDigits, x: Digits, n: u32) {
    let digits = div_ceil!(n);
    let bits = (n % DIGIT_BITS as u32) as i32;
    // Copy all digits except the MSD.
    let last = digits - 1;
    for i in 0..last {
        Ptr::to(&mut z.index(i)).assign(x.index(i));
    }
    // The MSD might contain extra bits that we don't want.
    let mut msd = x.index(last);
    if bits != 0 {
        let drop_ = DIGIT_BITS - bits;
        msd = (msd << drop_) >> drop_;
    }
    Ptr::to(&mut z.index(last)).assign(msd);
}

/// Z := 2**n - (least significant n bits of X).
#[inline]
pub unsafe fn truncate_and_sub_from_power_of_two(z: RWDigits, x: Digits, n: u32) {
    let digits = div_ceil!(n);
    let bits = (n % DIGIT_BITS as u32) as i32;
    // Process all digits except the MSD. Take X's digits, then simulate leading
    // zeroes.
    let last = digits - 1;
    let have_x = last.min(x.len());
    let mut borrow: usize = 0;
    let mut i: u32 = 0;
    while i < have_x {
        let a = digit_sub2(0, x.index(i), borrow, borrow.p());
        Ptr::to(&mut z.index(i)).assign(a);
        i += 1;
    }
    while i < last {
        let a = digit_sub(0, borrow, borrow.p());
        Ptr::to(&mut z.index(i)).assign(a);
        i += 1;
    }
    // The MSD might contain extra bits that we don't want.
    let mut msd: usize = if last < x.len() { x.index(last) } else { 0 };
    if bits == 0 {
        let a = digit_sub2(0, msd, borrow, borrow.p());
        Ptr::to(&mut z.index(last)).assign(a);
    } else {
        let drop_ = DIGIT_BITS - bits;
        msd = (msd << drop_) >> drop_;
        let minuend_msd: usize = 1 << bits;
        let result_msd = digit_sub2(minuend_msd, msd, borrow, borrow.p());
        rt::dcheck!(borrow == 0); // result < 2^n.
        // If all subtracted bits were zero, we have to get rid of the
        // materialized minuend_msd again.
        Ptr::to(&mut z.index(last)).assign(result_msd & (minuend_msd - 1));
    }
}

/// Z := (least significant n bits of X, interpreted as a signed n-bit integer).
/// Returns true if the result is negative; Z will hold the absolute value.
#[inline]
pub unsafe fn as_int_n(z: RWDigits, x: Digits, x_negative: bool, n: u32) -> bool {
    rt::dcheck!(x.len() > 0);
    rt::dcheck!(n > 0);
    rt::dcheck!(as_int_n_result_length(x, x_negative, n) > 0);
    let needed_digits = div_ceil!(n);
    let top_digit = x.index(needed_digits - 1);
    let compare_digit: usize = 1 << (n.wrapping_sub(1) % DIGIT_BITS as u32);
    // The canonical algorithm would be: convert negative numbers to two's
    // complement representation, truncate, convert back to sign+magnitude. To
    // avoid the conversions, we predict what the result would be:
    // When the (n-1)th bit is not set:
    //  - truncate the absolute value
    //  - preserve the sign.
    // When the (n-1)th bit is set:
    //  - subtract the truncated absolute value from 2**n to simulate two's
    //    complement representation
    //  - flip the sign, unless it's the special case where the input is negative
    //    and the result is the minimum n-bit integer. E.g. asIntN(3, -12) => -4.
    let has_bit = (top_digit & compare_digit) == compare_digit;
    if !has_bit {
        truncate_to_n_bits(z, x, n);
        return x_negative;
    }
    truncate_and_sub_from_power_of_two(z, x, n);
    if !x_negative {
        // Result is negative.
        return true;
    }
    // Scan for the special case (see above): if all bits below the (n-1)th
    // digit are zero, the result is negative.
    if (top_digit & compare_digit.wrapping_sub(1)) != 0 {
        return false;
    }
    let mut i = needed_digits.wrapping_sub(2) as i32;
    while i >= 0 {
        if x.index(i as u32) != 0 {
            return false;
        }
        i -= 1;
    }
    true
}

/// Returns -1 if this "asIntN" operation would be a no-op.
/// Returns -1 when the operation would return X unchanged.
#[inline]
pub unsafe fn as_int_n_result_length(x: Digits, x_negative: bool, n: u32) -> i32 {
    let needed_digits = div_ceil!(n);
    // Generally: decide based on number of digits, and bits in the top digit.
    if x.len() < needed_digits {
        return -1;
    }
    if x.len() > needed_digits {
        return needed_digits as i32;
    }
    let top_digit = x.index(needed_digits - 1);
    let compare_digit: usize = 1 << (n.wrapping_sub(1) % DIGIT_BITS as u32);
    if top_digit < compare_digit {
        return -1;
    }
    if top_digit > compare_digit {
        return needed_digits as i32;
    }
    // Special case: if X == -2**(n-1), truncation is a no-op.
    if !x_negative {
        return needed_digits as i32;
    }
    let mut i = needed_digits.wrapping_sub(2) as i32;
    while i >= 0 {
        if x.index(i as u32) != 0 {
            return needed_digits as i32;
        }
        i -= 1;
    }
    -1
}

/// Returns -1 if this "asUintN" operation would be a no-op.
/// Returns -1 when the operation would return X unchanged.
#[inline]
pub unsafe fn as_uint_n_pos_result_length(x: Digits, n: u32) -> i32 {
    let needed_digits = div_ceil!(n);
    if x.len() < needed_digits {
        return -1;
    }
    if x.len() > needed_digits {
        return needed_digits as i32;
    }
    let bits_in_top_digit = (n % DIGIT_BITS as u32) as i32;
    if bits_in_top_digit == 0 {
        return -1;
    }
    let top_digit = x.index(needed_digits - 1);
    if top_digit >> bits_in_top_digit == 0 {
        return -1;
    }
    needed_digits as i32
}

/// Z := (least significant n bits of X).
#[inline]
pub unsafe fn as_uint_n_pos(z: RWDigits, x: Digits, n: u32) {
    rt::dcheck!(as_uint_n_pos_result_length(x, n) > 0);
    truncate_to_n_bits(z, x, n);
}

/// Same, but X is the absolute value of a negative BigInt.
#[inline]
pub unsafe fn as_uint_n_neg(z: RWDigits, x: Digits, n: u32) { truncate_and_sub_from_power_of_two(z, x, n); }

/// The address in a pointer of the translated code, which is a `*mut T` or an `rt::Ptr<T>`.
#[inline(always)]
fn at(digits: impl rt::Pointer<Of = usize>) -> *mut usize { rt::Pointer::address(digits) }

// Digits are only aligned as the object is that they are in, to 4 bytes.
#[inline(always)]
unsafe fn get(digits: *const usize, i: usize) -> usize { digits.add(i).read_unaligned() }

#[inline(always)]
unsafe fn set(digits: *mut usize, i: usize, digit: usize) { digits.add(i).write_unaligned(digit); }

/// `x * y + a`: the low digit and the high one.
#[inline(always)]
fn times(x: usize, y: usize, a: usize) -> (usize, usize) {
    let sum = (x as u128).wrapping_mul(y as u128).wrapping_add(a as u128);
    (sum as usize, (sum >> 64) as usize)
}

/// `x * y + a + b`, which always fits in two digits.
#[inline(always)]
fn times_2(x: usize, y: usize, a: usize, b: usize) -> (usize, usize) {
    let sum = (x as u128).wrapping_mul(y as u128).wrapping_add(a as u128).wrapping_add(b as u128);
    (sum as usize, (sum >> 64) as usize)
}

/// z[..n + 1] = x[..n] * y, and + z[..n] with ADD. Returns the last digit.
#[inline(always)]
unsafe fn multiply_by_1<const ADD: bool>(z: *mut usize, x: *const usize, n: usize, y: usize) -> usize {
    let mut a0: usize = 0;
    let mut i = 0usize;
    while i < n {
        let (low, high) = if ADD { times_2(get(x, i), y, a0, get(z, i)) } else { times(get(x, i), y, a0) };
        set(z, i, low);
        a0 = high;
        i = i.wrapping_add(1);
    }
    set(z, n, a0);
    a0
}

/// The same for the two digits at `y`.
#[inline(always)]
unsafe fn multiply_by_2<const ADD: bool>(z: *mut usize, x: *const usize, n: usize, y: *const usize) -> usize {
    let (mut a0, mut a1): (usize, usize) = (0, 0);
    let mut i = 0usize;
    while i < n {
        let digit = get(x, i);
        let (low, carry) = if ADD { times_2(digit, get(y, 0), a0, get(z, i)) } else { times(digit, get(y, 0), a0) };
        set(z, i, low);
        let (s0, carry) = times_2(digit, get(y, 1), a1, carry);
        a0 = s0;
        a1 = carry;
        i = i.wrapping_add(1);
    }
    set(z, n, a0);
    set(z, n.wrapping_add(1), a1);
    a1
}

/// The same for four.
#[inline(always)]
unsafe fn multiply_by_4<const ADD: bool>(z: *mut usize, x: *const usize, n: usize, y: *const usize) -> usize {
    let (mut a0, mut a1, mut a2, mut a3): (usize, usize, usize, usize) = (0, 0, 0, 0);
    let mut i = 0usize;
    while i < n {
        let digit = get(x, i);
        let (low, carry) = if ADD { times_2(digit, get(y, 0), a0, get(z, i)) } else { times(digit, get(y, 0), a0) };
        set(z, i, low);
        let (s0, carry) = times_2(digit, get(y, 1), a1, carry);
        let (s1, carry) = times_2(digit, get(y, 2), a2, carry);
        let (s2, carry) = times_2(digit, get(y, 3), a3, carry);
        a0 = s0;
        a1 = s1;
        a2 = s2;
        a3 = carry;
        i = i.wrapping_add(1);
    }
    set(z, n, a0);
    set(z, n.wrapping_add(1), a1);
    set(z, n.wrapping_add(2), a2);
    set(z, n.wrapping_add(3), a3);
    a3
}

/// One digit times the four at `y`, on top of what the digits before have left.
#[inline(always)]
unsafe fn row_of_4(
    z: *mut usize,
    a: (usize, usize, usize, usize),
    digit: usize,
    y: *const usize,
) -> (usize, usize, usize, usize) {
    let (low, carry) = times(digit, get(y, 0), a.0);
    set(z, 0, low);
    let (s0, carry) = times_2(digit, get(y, 1), a.1, carry);
    let (s1, carry) = times_2(digit, get(y, 2), a.2, carry);
    let (s2, carry) = times_2(digit, get(y, 3), a.3, carry);
    (s0, s1, s2, carry)
}

/// 256 bits times 256 bits, as cryptography has them.
#[inline(always)]
unsafe fn multiply_4_by_4(z: *mut usize, x: *const usize, y: *const usize) -> usize {
    let digit = get(x, 0);
    let (low, carry) = times(digit, get(y, 0), 0);
    set(z, 0, low);
    let (s0, carry) = times(digit, get(y, 1), carry);
    let (s1, carry) = times(digit, get(y, 2), carry);
    let (s2, carry) = times(digit, get(y, 3), carry);
    let a = row_of_4(z.add(1), (s0, s1, s2, carry), get(x, 1), y);
    let a = row_of_4(z.add(2), a, get(x, 2), y);
    let a = row_of_4(z.add(3), a, get(x, 3), y);
    set(z, 4, a.0);
    set(z, 5, a.1);
    set(z, 6, a.2);
    set(z, 7, a.3);
    a.3
}

unsafe fn multiply_blocks(z: *mut usize, x: *const usize, xn: usize, y: *const usize, yn: usize) -> usize {
    let mut top;
    let mut j;
    if yn >= 4 {
        top = multiply_by_4::<false>(z, x, xn, y);
        j = 4usize;
    } else {
        top = multiply_by_2::<false>(z, x, xn, y);
        j = 2;
    }
    while yn.wrapping_sub(j) >= 4 {
        top = multiply_by_4::<true>(z.add(j), x, xn, y.add(j));
        j = j.wrapping_add(4);
    }
    if yn.wrapping_sub(j) >= 2 {
        top = multiply_by_2::<true>(z.add(j), x, xn, y.add(j));
        j = j.wrapping_add(2);
    }
    if j < yn {
        top = multiply_by_1::<true>(z.add(j), x, xn, get(y, j));
    }
    top
}

#[cold]
#[inline(never)]
unsafe fn clear(z: *mut usize, from: usize, len: usize) {
    for i in from..len {
        set(z, i, 0);
    }
}

/// Sets what `z` has from `from` on to 0, which is nothing most often. Returns the last digit of `z`, which is `top` then.
#[inline(always)]
unsafe fn clear_rest(z: *mut usize, from: usize, len: usize, top: usize) -> usize {
    if from < len {
        clear(z, from, len);
        return 0;
    }
    top
}

/// z[i..i + N] = x[i..i + N] + y[i..i + N] + carry. Returns the carry and the last digit.
#[inline(always)]
unsafe fn add_block<const N: usize>(
    z: *mut usize,
    x: *const usize,
    y: *const usize,
    i: usize,
    carry: bool,
) -> (bool, usize) {
    let mut last = (carry, 0);
    for k in i..i.wrapping_add(N) {
        let (sum, carry) = get(x, k).carrying_add(get(y, k), last.0);
        set(z, k, sum);
        last = (carry, sum);
    }
    last
}

/// The same for a difference.
#[inline(always)]
unsafe fn subtract_block<const N: usize>(
    z: *mut usize,
    x: *const usize,
    y: *const usize,
    i: usize,
    borrow: bool,
) -> (bool, usize) {
    let mut last = (borrow, 0);
    for k in i..i.wrapping_add(N) {
        let (difference, borrow) = get(x, k).borrowing_sub(get(y, k), last.0);
        set(z, k, difference);
        last = (borrow, difference);
    }
    last
}

/// The blocks of {add_digits} after the first one.
#[inline(never)]
unsafe fn add_blocks(z: *mut usize, x: *const usize, y: *const usize, n: usize, first: (bool, usize)) -> (bool, usize) {
    let mut last = first;
    let mut i = 4usize;
    while n.wrapping_sub(i) >= 4 {
        last = add_block::<4>(z, x, y, i, last.0);
        i = i.wrapping_add(4);
    }
    last
}

#[inline(never)]
unsafe fn subtract_blocks(
    z: *mut usize,
    x: *const usize,
    y: *const usize,
    n: usize,
    first: (bool, usize),
) -> (bool, usize) {
    let mut last = first;
    let mut i = 4usize;
    while n.wrapping_sub(i) >= 4 {
        last = subtract_block::<4>(z, x, y, i, last.0);
        i = i.wrapping_add(4);
    }
    last
}

/// z[..n] = x[..n] + y[..n]. Returns the carry and the last digit. In blocks, since the carry stays in the flag only where nothing jumps.
#[inline(always)]
unsafe fn add_digits(z: *mut usize, x: *const usize, y: *const usize, n: usize) -> (bool, usize) {
    let mut last = (false, 0);
    if n >= 4 {
        last = add_block::<4>(z, x, y, 0, false);
        if n >= 8 {
            last = add_blocks(z, x, y, n, last);
        }
    }
    if n & 2 != 0 {
        last = add_block::<2>(z, x, y, n & !3, last.0);
    }
    if n & 1 != 0 {
        last = add_block::<1>(z, x, y, n & !1, last.0);
    }
    last
}

/// z[..n] = x[..n] - y[..n]. Returns the borrow and the last digit.
#[inline(always)]
unsafe fn subtract_digits(z: *mut usize, x: *const usize, y: *const usize, n: usize) -> (bool, usize) {
    let mut last = (false, 0);
    if n >= 4 {
        last = subtract_block::<4>(z, x, y, 0, false);
        if n >= 8 {
            last = subtract_blocks(z, x, y, n, last);
        }
    }
    if n & 2 != 0 {
        last = subtract_block::<2>(z, x, y, n & !3, last.0);
    }
    if n & 1 != 0 {
        last = subtract_block::<1>(z, x, y, n & !1, last.0);
    }
    last
}

/// x[..n] < y[..n]. Most often the last digits say so.
#[inline(always)]
unsafe fn less(x: *const usize, y: *const usize, n: usize) -> bool {
    let mut i = n;
    while i > 0 {
        i = i.wrapping_sub(1);
        let (a, b) = (get(x, i), get(y, i));
        if a != b {
            return a < b;
        }
    }
    false
}

/// z[from..to] = these digits of x * y, without what the ones before them carry. Returns the digit that follows, or what it has so far.
#[inline(always)]
unsafe fn multiply_columns(
    z: *mut usize,
    x: *const usize,
    xn: usize,
    y: *const usize,
    yn: usize,
    from: usize,
    to: usize,
) -> usize {
    let (mut s0, mut s1, mut s2): (usize, usize, usize) = (0, 0, 0);
    let mut i = from;
    while i < to {
        let mut j = if i >= yn { i.wrapping_sub(yn).wrapping_add(1) } else { 0 };
        let last = if i < xn { i } else { xn.wrapping_sub(1) };
        while j <= last {
            let (low, high) = times(get(x, j), get(y, i.wrapping_sub(j)), 0);
            let (sum, carry) = s0.overflowing_add(low);
            s0 = sum;
            let (sum, carry) = s1.carrying_add(high, carry);
            s1 = sum;
            s2 = s2.wrapping_add(carry as usize);
            j = j.wrapping_add(1);
        }
        set(z, i, s0);
        s0 = s1;
        s1 = s2;
        s2 = 0;
        i = i.wrapping_add(1);
    }
    s0
}

/// {CachedModFold} for 256 bits and what is less than 256 or has 512, up to the last subtractions. All digits stay in registers.
/// Returns what is above them.
#[inline(always)]
unsafe fn fold_4_digits(r: *mut usize, a: *const usize, twice: bool, b: *const usize, c: usize) -> usize {
    let (mut r0, mut r1, mut r2, mut r3) = (get(a, 0), get(a, 1), get(a, 2), get(a, 3));
    let mut over = false;
    if twice {
        let (s0, carry) = times(get(a, 4), c, r0);
        let (s1, carry) = times_2(get(a, 5), c, r1, carry);
        let (s2, carry) = times_2(get(a, 6), c, r2, carry);
        let (s3, carry) = times_2(get(a, 7), c, r3, carry);
        let (low, high) = times(carry, c, 0);
        let (s0, carry) = s0.overflowing_add(low);
        let (s1, carry) = s1.carrying_add(high, carry);
        let (s2, carry) = s2.carrying_add(0, carry);
        let (s3, carry) = s3.carrying_add(0, carry);
        (r0, r1, r2, r3, over) = (s0, s1, s2, s3, carry);
    }
    // For 2^255 - 19 and the like it is as likely as not that this has to be done, so it takes no branch. (Of `select_unpredictable` Rattle makes one when there are several.)
    let (d0, borrow) = r0.overflowing_sub(get(b, 0));
    let (d1, borrow) = r1.borrowing_sub(get(b, 1), borrow);
    let (d2, borrow) = r2.borrowing_sub(get(b, 2), borrow);
    let (d3, borrow) = r3.borrowing_sub(get(b, 3), borrow);
    let keep = (borrow & !over) as usize;
    let keep = (0 as usize).wrapping_sub(keep);
    set(r, 0, d0 ^ ((d0 ^ r0) & keep));
    set(r, 1, d1 ^ ((d1 ^ r1) & keep));
    set(r, 2, d2 ^ ((d2 ^ r2) & keep));
    set(r, 3, d3 ^ ((d3 ^ r3) & keep));
    (over & !borrow) as usize
}

/// The same for all others, without a subtraction.
#[inline(always)]
unsafe fn fold_digits(r: *mut usize, a: *const usize, a_len: usize, n: usize, c: usize) -> usize {
    // Each column sums A[i] + A[n+i]*c + carry, which for digit base D is at
    // most (D-1) + (D-1)^2 + (D-1) == D^2 - 1. It therefore fits in two digits
    // and {carry} stays single-digit for any {c}, including ~digit_t{0}.
    let more = a_len.wrapping_sub(n);
    let mut carry: usize = 0;
    let mut i = 0usize;
    while i < more {
        let (low, high) = times_2(get(a, n.wrapping_add(i)), c, get(a, i), carry);
        set(r, i, low);
        carry = high;
        i = i.wrapping_add(1);
    }
    while i < n {
        let (sum, over) = get(a, i).overflowing_add(carry);
        set(r, i, sum);
        carry = over as usize;
        i = i.wrapping_add(1);
    }
    if carry != 0 {
        let (low, high) = times(carry, c, get(r, 0));
        set(r, 0, low);
        carry = high;
        i = 1;
        while i < n && carry != 0 {
            let (sum, over) = get(r, i).overflowing_add(carry);
            set(r, i, sum);
            carry = over as usize;
            i = i.wrapping_add(1);
        }
    }
    carry
}
