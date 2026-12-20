// Copyright 2021 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/bigint-inl.h, src/bigint/bigint.h

use std::ptr;
use crate::include::v8_maybe::OpAssign;
use crate::lib::memory::{CallWithPtr, CallWithPtrStr, Delete, UniquePtrArray, default_delete, unique_ptr};
use crate::lib::utility::{pair, swap_mut_3};
use crate::src::numbers::conversions::Parse;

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
    pub digits: *mut usize,
    pub len: u32,
}

impl Digits {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).digits = (*other).digits;
        (*this).len = (*other).len;
        this
    }
}

rt::forward!(Digits as OpAssign<*mut Digits, (), (), ()>: op_assign(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);

impl Digits {
    /// This is the constructor intended for public consumption.
    #[inline]
    pub unsafe fn with_mem(mem: *const usize, len: u32) -> Self { Self::with_mem_mut(mem as *mut usize, len) }

    #[inline]
    pub unsafe fn with_mem_mut(mem: *mut usize, len: u32) -> Self {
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
    pub unsafe fn new() -> Self { Self::with_mem_mut(ptr::null_mut(), 0) }

    /// Alternative way to get a "slice" view into another Digits object.
    #[inline]
    pub unsafe fn add(this: *mut Self, i: u32) -> Self {
        Self::with_mem_mut((*this).digits.offset(i as isize), (*this).len.wrapping_sub(i))
    }

    /// Provides access to individual digits.
    #[inline]
    pub unsafe fn index(this: *mut Self, i: u32) -> usize { Self::read_4byte_aligned(this, i) }

    /// Convenience accessor for the most significant digit.
    #[inline]
    pub unsafe fn msd(this: *mut Self) -> usize { Self::read_4byte_aligned(this, (*this).len.wrapping_sub(1)) }

    /// Checks "pointer equality" (does not compare digits contents).
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.digits == other.digits && self.len == other.len }

    /// Decrements {len} until there are no leading zero digits left.
    #[inline]
    pub unsafe fn normalize(this: *mut Self) {
        while (*this).len > 0 && Self::msd(this) == 0 {
            (*this).len = (*this).len.wrapping_sub(1);
        }
    }

    /// Unconditionally drops exactly one leading zero digit.
    #[inline]
    pub unsafe fn trim_one(this: *mut Self) { (*this).len = (*this).len.wrapping_sub(1); }

    #[inline]
    pub unsafe fn len(this: *mut Self) -> u32 { (*this).len }

    #[inline]
    pub unsafe fn digits(self) -> *const usize { self.digits }

    /// We require externally-provided digits arrays to be 4-byte aligned, but
    /// not necessarily 8-byte aligned; so on 64-bit platforms we use memcpy
    /// to allow unaligned reads.
    #[inline]
    pub unsafe fn read_4byte_aligned(this: *mut Self, i: u32) -> usize {
        if size_of::<usize>() == 4 {
            *(*this).digits.offset(i as isize)
        } else {
            let result: usize = ((*this).digits.offset(i as isize) as *const usize).read_unaligned();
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

/// 64-bit platform. We only require digits arrays to be 4-byte aligned,
/// so we use a wrapper class to allow regular array syntax while
/// performing unaligned memory accesses under the hood.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WritableDigitReference {
    pub ptr: *mut u32,
}

impl WritableDigitReference {
    /// Support "X[i] = x" notation.
    #[inline]
    pub unsafe fn assign(this: *mut Self, digit: usize) { ((*this).ptr as *mut usize).write_unaligned(digit); }

    /// Support "X[i] = Y[j]" notation.
    #[inline]
    pub unsafe fn assign_writable_digit_reference(this: *mut Self, src: Self) -> *mut Self {
        rt::memcpy_inline((*this).ptr as *mut rt::c_void, src.ptr as *const rt::c_void, size_of::<usize>());
        this
    }

    /// Support "x = X[i]" notation.
    #[inline]
    pub unsafe fn to_usize(this: *mut Self) -> usize {
        let result: usize = ((*this).ptr as *const usize).read_unaligned();
        result
    }

    /// Primary constructor.
    #[inline]
    pub unsafe fn new(ptr: *mut usize) -> Self { Self { ptr: ptr as *mut u32 } }
}

impl RWDigits {
    #[inline]
    pub unsafe fn new(mem: *mut usize, len: u32) -> Self { Self { base: Digits::with_mem_mut(mem, len) } }

    #[inline]
    pub unsafe fn with_src(src: Self, offset: u32, len: u32) -> Self {
        Self { base: Digits::with_src(src.base, offset, len) }
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, i: u32) -> Self {
        Self::new((*this).base.digits.offset(i as isize), (*this).base.len.wrapping_sub(i))
    }

    #[inline]
    pub unsafe fn index(this: *mut Self, i: u32) -> WritableDigitReference {
        WritableDigitReference::new((*this).base.digits.offset(i as isize))
    }

    #[inline]
    pub unsafe fn digits(this: *mut Self) -> *mut usize { (*this).base.digits }

    #[inline]
    pub unsafe fn set_len(this: *mut Self, len: u32) { (*this).base.len = len; }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        rt::memset((*this).base.digits as *mut rt::c_void, 0i32, (*this).base.len as usize * size_of::<usize>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Platform {
    pub vptr: *const rt::Table,
}

impl Platform {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(PLATFORM_VTABLE) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformDeleter {
    pub platform: *mut Platform,
}

impl PlatformDeleter {
    #[inline]
    pub unsafe fn new(platform: *mut Platform) -> Self { Self { platform } }

    #[inline]
    pub unsafe fn call(self, ptr: *mut usize) { Platform::free(self.platform, ptr); }
}

impl Platform {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const PlatformVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    /// Embedders can choose their own allocator for temporary buffers.
    #[inline(always)]
    pub unsafe fn allocate(this: *mut Self, count: usize) -> *mut usize {
        ((**(this as *const *const PlatformVtable)).allocate)(this, count)
    }

    #[inline(always)]
    pub unsafe fn free(this: *mut Self, ptr: *mut usize) {
        ((**(this as *const *const PlatformVtable)).free)(this, ptr)
    }

    /// This method will be queried every now and then by long-running operations,
    /// giving embedders the ability to interrupt such operations.
    #[inline(always)]
    pub unsafe fn interrupt_requested(this: *mut Self) -> bool {
        ((**(this as *const *const PlatformVtable)).interrupt_requested)(this)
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
        destroy: Platform::destroy,
        delete: |p0| unsafe {
            Platform::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        allocate: |p0, p1| rt::pure_virtual(),
        free: |p0, p1| rt::pure_virtual(),
        interrupt_requested: |p0| rt::pure_virtual(),
    },
},));

rt::forward!(Platform as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);
rt::forward!(PlatformDeleter as CallWithPtrStr<usize>: call(this: Self, ptr: *mut usize) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatform {
    pub base: Platform,
}

impl DefaultPlatform {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Platform::new() };
        this.base.vptr = rt::table!(DEFAULT_PLATFORM_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Platform::destroy(this as *mut Platform); }

    #[inline]
    pub unsafe fn allocate(this: *mut Self, count: usize) -> *mut usize {
        rt::operator_new_array(rt::array_size::<usize>(count, 0)) as *mut usize
    }

    #[inline]
    pub unsafe fn free(this: *mut Self, ptr: *mut usize) {
        if !ptr.is_null() {
            rt::operator_delete_array(ptr as *mut rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn interrupt_requested(this: *mut Self) -> bool { false }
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
        destroy: DefaultPlatform::destroy,
        delete: |p0| unsafe {
            DefaultPlatform::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        allocate: DefaultPlatform::allocate,
        free: DefaultPlatform::free,
        interrupt_requested: DefaultPlatform::interrupt_requested,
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
    pub small_scratch: UniquePtrArray<PlatformDeleter, usize>,
    pub cached_inverse_storage: UniquePtrArray<PlatformDeleter, usize>,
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
    pub unsafe fn call(this: *mut Self, proc: *mut Processor) { Processor::dispose(proc); }
}

impl Processor {
    /// Takes ownership of {platform}.
    #[inline]
    pub unsafe fn make(platform: *mut Platform) -> *mut Self {
        rt::new_at(rt::operator_new(size_of::<Self>()) as *mut Self, Self::new(platform))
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
    pub unsafe fn get_cached_divisor(this: *mut Self) -> *mut Digits { &raw mut (*this).cached_divisor.base }

    /// To help callers determine divisors that are worth caching, we offer
    /// a counter.
    #[inline]
    pub unsafe fn inc_divisor_count(this: *mut Self) -> i32 {
        (*this).divisor_count = (*this).divisor_count.wrapping_add(1);
        (*this).divisor_count
    }

    #[inline]
    pub unsafe fn reset_divisor_count(this: *mut Self) { (*this).divisor_count = 1; }

    /// Callers that want to ensure that the next small operation won't be the
    /// one that exhausts the interrupt check budget and thereby causes an
    /// interrupt check can call this to reset the budget.
    #[inline]
    pub unsafe fn reset_interrupt_check_budget(this: *mut Self) { (*this).work_estimate = 0; }

    #[inline]
    pub unsafe fn platform(this: *mut Self) -> *mut Platform { (*this).platform.get() }

    #[inline]
    pub unsafe fn new(platform: *mut Platform) -> Self {
        Self {
            platform: unique_ptr::with_ptr(platform),
            status: Status::Ok,
            work_estimate: 0,
            small_scratch: UniquePtrArray::<PlatformDeleter, usize>::with_mutrtcvoid(
                ptr::null_mut(),
                PlatformDeleter::new(platform),
            ),
            cached_inverse_storage: UniquePtrArray::<PlatformDeleter, usize>::with_mutrtcvoid(
                ptr::null_mut(),
                PlatformDeleter::new(platform),
            ),
            cached_divisor: RWDigits::new(ptr::null_mut(), 0),
            cached_inverse: RWDigits::new(ptr::null_mut(), 0),
            cached_inverse_allocated_length: 0,
            divisor_count: 0,
            cached_mod_fold_factor: 0,
        }
    }

    /// Use {Destroy} or {Destroyer} instead of the destructor directly.
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrArray::destroy_3(&raw mut (*this).cached_inverse_storage);
        UniquePtrArray::destroy_3(&raw mut (*this).small_scratch);
        unique_ptr::destroy::<(), (), ()>(&raw mut (*this).platform);
    }

    /// Number of digits to keep around, to reduce the number of allocations.
    /// Arbitrarily chosen; should be large enough to hold a few scratch areas
    /// for commonly-occurring BigInt sizes. In particular, make it large enough
    /// for the needs of {cached_mod}.
    pub const SMALL_SCRATCH_SIZE: u32 = 100;

    #[inline]
    pub unsafe fn get_small_scratch(this: *mut Self) -> RWDigits {
        if !(*this).small_scratch.to_bool() {
            UniquePtrArray::reset_with_ptr_ptr(
                &raw mut (*this).small_scratch,
                Platform::allocate((*this).platform.arrow(), Self::SMALL_SCRATCH_SIZE as usize),
            );
        }
        RWDigits::new((*this).small_scratch.get(), Self::SMALL_SCRATCH_SIZE)
    }

    #[inline]
    pub unsafe fn get_small_scratch_no_check(this: *mut Self) -> RWDigits {
        RWDigits::new((*this).small_scratch.get(), Self::SMALL_SCRATCH_SIZE)
    }

    #[inline]
    pub unsafe fn get_cached_inverse(this: *mut Self) -> *mut Digits { &raw mut (*this).cached_inverse.base }

    #[inline]
    pub unsafe fn get_cached_mod_fold_factor(this: *mut Self) -> usize { (*this).cached_mod_fold_factor }

    #[inline]
    pub unsafe fn set_cached_mod_fold_factor(this: *mut Self, factor: usize) {
        (*this).cached_mod_fold_factor = factor;
    }
}

rt::forward!(ProcessorDestroyer as CallWithPtr<Processor>: call(this: *mut Self, proc: *mut Processor) = Self::call);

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
pub unsafe fn multiply_result_length(mut x: Digits, mut y: Digits) -> u32 {
    Digits::len(&raw mut x).wrapping_add(Digits::len(&raw mut y))
}

#[inline]
pub unsafe fn modulo_result_length(mut b: Digits) -> u32 { Digits::len(&raw mut b) }

#[inline]
pub unsafe fn as_uint_n_neg_result_length(n: u32) -> u32 { n.wrapping_sub(1) / DIGIT_BITS as u32 + 1 }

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
    pub data: *mut usize,
    pub end: *mut usize,
    pub capacity: *mut usize,
    pub platform: *mut Platform,
}

impl GrowableDigitsVector {
    #[inline]
    pub unsafe fn new(platform: *mut Platform) -> Self {
        Self { data: ptr::null_mut(), end: ptr::null_mut(), capacity: ptr::null_mut(), platform }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).data.is_null() {
            Platform::free((*this).platform, (*this).data);
        }
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, capacity: usize) {
        rt::dcheck!((*this).capacity.is_null()); // Only call Init() once.
        (*this).end = Platform::allocate((*this).platform, capacity);
        (*this).data = (*this).end;
        (*this).capacity = (*this).data.add(capacity);
    }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, value: usize) {
        if (*this).end == (*this).capacity {
            // Grow by 2x.
            let capacity = rt::ptr_diff((*this).capacity, (*this).data) as usize;
            let new_data = Platform::allocate((*this).platform, 2usize.wrapping_mul(capacity));
            rt::memcpy(
                new_data as *mut rt::c_void,
                (*this).data as *const rt::c_void,
                capacity.wrapping_mul(size_of::<usize>()),
            );
            Platform::free((*this).platform, (*this).data);
            (*this).data = new_data;
            (*this).capacity = (*this).data.add(2usize.wrapping_mul(capacity));
            (*this).end = (*this).data.add(capacity);
        }
        let v = (*this).end;
        (*this).end = v.add(1);
        *v = value;
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end == (*this).data }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end, (*this).data) as usize }

    #[inline]
    pub unsafe fn index(this: *const Self, i: usize) -> usize { *(*this).data.add(i) }

    #[inline]
    pub unsafe fn back(this: *const Self) -> usize { *(*this).end.sub(1) }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut usize { (*this).data }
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
    pub unsafe fn destroy(this: *mut Self) { GrowableDigitsVector::destroy(&raw mut (*this).heap_parts); }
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
    pub unsafe fn new(max_digits: u32, platform: *mut Platform) -> Self {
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
    pub unsafe fn result(this: *mut Self) -> FromStringAccumulatorResult { (*this).result }

    #[inline]
    pub unsafe fn result_length(this: *mut Self) -> u32 {
        (*this).stack_parts_used.max(GrowableDigitsVector::size(&raw const (*this).heap_parts) as u32)
    }

    // Step 4: Use BigIntProcessor::from_string() to retrieve the result into an
    // {RWDigits} struct allocated for the size returned by step 3.

    /// Users may wish to align when to use stack or heap memory.
    pub const STACK_PARTS: u32 = 8;
}

impl rt::Destroy for FromStringAccumulator {
    #[inline(always)]
    unsafe fn destroy(this: *mut FromStringAccumulator) { FromStringAccumulator::destroy(this) }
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
    pub unsafe fn parse_power_two_str_2(
        this: *mut Self,
        mut current: *const u8,
        end: *const u8,
        radix: usize,
    ) -> *const u8 {
        (*this).radix = radix as u8;
        let char_bits = *(CHAR_BITS.p() as *const u8).add(radix >> 2) as i32;
        let mut bits_left: i32 = 0;
        let mut done = false;
        loop {
            let mut part: usize = 0;
            bits_left = DIGIT_BITS;
            loop {
                let mut d: usize = 0; // Numeric value of the current character {c}.
                let c = *current as u32;
                if c > 127 || {
                    d = *(CHAR_VALUE.p() as *const u8).offset(c as isize) as usize;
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
            if !Self::add_part(this, part) {
                return current;
            }
            if done {
                break;
            }
        }
        // We use the unused {last_multiplier} field to
        // communicate how many bits are unused in the last part.
        (*this).last_multiplier = bits_left as usize;
        current
    }

    #[inline(always)]
    pub unsafe fn parse_power_two_u16(
        this: *mut Self,
        mut current: *const u16,
        end: *const u16,
        radix: usize,
    ) -> *const u16 {
        (*this).radix = radix as u8;
        let char_bits = *(CHAR_BITS.p() as *const u8).add(radix >> 2) as i32;
        let mut bits_left: i32 = 0;
        let mut done = false;
        loop {
            let mut part: usize = 0;
            bits_left = DIGIT_BITS;
            loop {
                let mut d: usize = 0; // Numeric value of the current character {c}.
                let c = *current as u32;
                if c > 127 || {
                    d = *(CHAR_VALUE.p() as *const u8).offset(c as isize) as usize;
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
            if !Self::add_part(this, part) {
                return current;
            }
            if done {
                break;
            }
        }
        // We use the unused {last_multiplier} field to
        // communicate how many bits are unused in the last part.
        (*this).last_multiplier = bits_left as usize;
        current
    }

    /// Step 2: Call this method to read all characters.
    /// {CharIt} should be a forward iterator and
    /// std::iterator_traits<CharIt>::value_type shall be a character type, such as
    /// uint8_t or uint16_t. {end} should be one past the last character (i.e.
    /// {start == end} would indicate an empty string). Returns the current
    /// position when an invalid character is encountered.
    #[inline(always)]
    pub unsafe fn parse_str_2(this: *mut Self, start: *const u8, end: *const u8, radix: usize) -> *const u8 {
        // DCHECK(2 <= radix && radix <= 36);
        let mut current = start;
        // The max supported radix is 36, and Math.log2(36) == 5.169..., so we
        // need at most 5.17 bits per char.
        // DCHECK(end >= start);
        (*this).inline_everything = rt::ptr_diff(end, start) as u32 <= INLINE_THRESHOLD;
        if !(*this).inline_everything && (radix & radix.wrapping_sub(1)) == 0 {
            return Self::parse_power_two_str_2(this, start, end, radix);
        }
        let mut done = false;
        loop {
            let mut multiplier: usize = 1;
            let mut part: usize = 0;
            loop {
                let mut d: usize = 0; // Numeric value of the current character {c}.
                let c = *current as u32;
                if c > 127 || {
                    d = *(CHAR_VALUE.p() as *const u8).offset(c as isize) as usize;
                    d
                } >= radix
                {
                    done = true;
                    break;
                }
                let mut new_multiplier: usize = 0;
                if rt::mul_overflow(multiplier, radix, &raw mut new_multiplier) {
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
            if !Self::add_part_with_part(this, multiplier, part, done) {
                return current;
            }
            if done {
                break;
            }
        }
        current
    }

    #[inline(always)]
    pub unsafe fn parse_u16(this: *mut Self, start: *const u16, end: *const u16, radix: usize) -> *const u16 {
        // DCHECK(2 <= radix && radix <= 36);
        let mut current = start;
        // The max supported radix is 36, and Math.log2(36) == 5.169..., so we
        // need at most 5.17 bits per char.
        // DCHECK(end >= start);
        (*this).inline_everything = rt::ptr_diff(end, start) as u32 <= INLINE_THRESHOLD;
        if !(*this).inline_everything && (radix & radix.wrapping_sub(1)) == 0 {
            return Self::parse_power_two_u16(this, start, end, radix);
        }
        let mut done = false;
        loop {
            let mut multiplier: usize = 1;
            let mut part: usize = 0;
            loop {
                let mut d: usize = 0; // Numeric value of the current character {c}.
                let c = *current as u32;
                if c > 127 || {
                    d = *(CHAR_VALUE.p() as *const u8).offset(c as isize) as usize;
                    d
                } >= radix
                {
                    done = true;
                    break;
                }
                let mut new_multiplier: usize = 0;
                if rt::mul_overflow(multiplier, radix, &raw mut new_multiplier) {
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
            if !Self::add_part_with_part(this, multiplier, part, done) {
                return current;
            }
            if done {
                break;
            }
        }
        current
    }
}

rt::forward!(FromStringAccumulator as Parse<u8, *const u8>: parse(this: *mut Self, start: *const u8, end: *const u8, radix: usize) -> *const u8 = Self::parse_str_2);
rt::forward!(FromStringAccumulator as Parse<u16, *const u16>: parse(this: *mut Self, start: *const u16, end: *const u16, radix: usize) -> *const u16 = Self::parse_u16);

/// The max supported radix is 36, and Math.log2(36) == 5.169..., so we
/// need at most 5.17 bits per char.
pub const INLINE_THRESHOLD: u32 = FromStringAccumulator::STACK_PARTS * DIGIT_BITS as u32 * 100 / 517;

impl FromStringAccumulator {
    #[inline(always)]
    pub unsafe fn add_part_with_part(this: *mut Self, multiplier: usize, part: usize, is_last: bool) -> bool {
        if (*this).inline_everything {
            // Inlined version of {multiply_single}.
            let mut carry = part;
            let mut high: usize = 0;
            let mut i: u32 = 0;
            while i < (*this).stack_parts_used {
                let mut result = (*(&raw mut (*this).stack_parts as *mut usize).offset(i as isize) as u128)
                    .wrapping_mul(multiplier as u128);
                let new_high = (result >> DIGIT_BITS) as usize;
                let low = result as usize;
                result = (low as u128).wrapping_add(high as u128).wrapping_add(carry as u128);
                carry = (result >> DIGIT_BITS) as usize;
                *(&raw mut (*this).stack_parts as *mut usize).offset(i as isize) = result as usize;
                high = new_high;
                i += 1;
            }
            high = high.wrapping_add(carry);
            if high != 0 {
                let v = (*this).stack_parts_used;
                (*this).stack_parts_used = v.wrapping_add(1);
                *(&raw mut (*this).stack_parts as *mut usize).offset(v as isize) = high;
            }
            rt::dcheck!((*this).stack_parts_used <= Self::STACK_PARTS);
            return true;
        }
        if is_last {
            (*this).last_multiplier = multiplier;
        } else {
            rt::dcheck!((*this).max_multiplier == 0 || (*this).max_multiplier == multiplier);
            (*this).max_multiplier = multiplier;
        }
        Self::add_part(this, part)
    }

    #[inline(always)]
    pub unsafe fn add_part(this: *mut Self, part: usize) -> bool {
        if (*this).stack_parts_used < Self::STACK_PARTS {
            let v = (*this).stack_parts_used;
            (*this).stack_parts_used = v.wrapping_add(1);
            *(&raw mut (*this).stack_parts as *mut usize).offset(v as isize) = part;
            return true;
        }
        if GrowableDigitsVector::size(&raw const (*this).heap_parts) == 0 {
            // Initialize heap storage. Copy the stack part to make things easier later.
            GrowableDigitsVector::init(&raw mut (*this).heap_parts, (Self::STACK_PARTS * 2) as usize);
            for i in 0..Self::STACK_PARTS {
                GrowableDigitsVector::push_back(
                    &raw mut (*this).heap_parts,
                    *(&raw mut (*this).stack_parts as *mut usize).offset(i as isize),
                );
            }
        }
        if GrowableDigitsVector::size(&raw const (*this).heap_parts) as u32 >= (*this).max_digits {
            (*this).result = FromStringAccumulatorResult::MaxSizeExceeded;
            return false;
        }
        GrowableDigitsVector::push_back(&raw mut (*this).heap_parts, part);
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
pub unsafe fn digit_add2(a: usize, b: usize, carry: *mut usize) -> usize {
    let result = (a as u128).wrapping_add(b as u128);
    *carry = (result >> DIGIT_BITS) as usize;
    result as usize
}

/// This compiles to slightly better machine code than repeated invocations
/// of {digit_add2}.
#[inline]
pub unsafe fn digit_add3(a: usize, b: usize, c: usize, carry: *mut usize) -> usize {
    let result = (a as u128).wrapping_add(b as u128).wrapping_add(c as u128);
    *carry = (result >> DIGIT_BITS) as usize;
    result as usize
}

/// {borrow} will be set to 0 or 1.
#[inline]
pub unsafe fn digit_sub(a: usize, b: usize, borrow: *mut usize) -> usize {
    let result = (a as u128).wrapping_sub(b as u128);
    *borrow = ((result >> DIGIT_BITS) & 1) as usize;
    result as usize
}

/// {borrow_out} will be set to 0 or 1.
#[inline]
pub unsafe fn digit_sub2(a: usize, b: usize, borrow_in: usize, borrow_out: *mut usize) -> usize {
    let subtrahend = (b as u128).wrapping_add(borrow_in as u128);
    let result = (a as u128).wrapping_sub(subtrahend);
    *borrow_out = ((result >> DIGIT_BITS) & 1) as usize;
    result as usize
}

/// Returns the low half of the result. High half is in {high}.
#[inline]
pub unsafe fn digit_mul(a: usize, b: usize, high: *mut usize) -> usize {
    let result = (a as u128).wrapping_mul(b as u128);
    *high = (result >> DIGIT_BITS) as usize;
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
pub unsafe fn compare_no_normalize(mut a: Digits, mut b: Digits) -> i32 {
    rt::dcheck!(Digits::len(&raw mut a) < 2147483647 && Digits::len(&raw mut b) < 2147483647);
    let diff = Digits::len(&raw mut a).wrapping_sub(Digits::len(&raw mut b)) as i32;
    if diff != 0 {
        return diff;
    }
    let mut i = Digits::len(&raw mut a).wrapping_sub(1) as i32;
    while i >= 0 && Digits::index(&raw mut a, i as u32) == Digits::index(&raw mut b, i as u32) {
        i -= 1;
    }
    if i < 0 {
        return 0;
    }
    if Digits::index(&raw mut a, i as u32) > Digits::index(&raw mut b, i as u32) { 1 } else { -1 }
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
pub unsafe fn compare(mut a: Digits, mut b: Digits) -> i32 {
    Digits::normalize(&raw mut a);
    Digits::normalize(&raw mut b);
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
pub unsafe fn subtract_with_normalization(z: RWDigits, mut x: Digits, mut y: Digits) {
    Digits::normalize(&raw mut x);
    Digits::normalize(&raw mut y);
    subtract_digits_(z, x, y);
}

/// Addition of signed integers. Returns true if the result is negative.
#[inline]
pub unsafe fn add_signed(z: RWDigits, mut x: Digits, x_negative: bool, mut y: Digits, y_negative: bool) -> bool {
    if x_negative == y_negative {
        add_digits_(z, x, y);
        return x_negative;
    }
    Digits::normalize(&raw mut x);
    Digits::normalize(&raw mut y);
    if compare_no_normalize(x, y) >= 0 {
        subtract_digits_(z, x, y);
        return x_negative;
    }
    subtract_digits_(z, y, x);
    !x_negative
}

/// Subtraction of signed integers. Returns true if the result is negative.
#[inline]
pub unsafe fn subtract_signed(z: RWDigits, mut x: Digits, x_negative: bool, mut y: Digits, y_negative: bool) -> bool {
    if x_negative != y_negative {
        add_digits_(z, x, y);
        return x_negative;
    }
    Digits::normalize(&raw mut x);
    Digits::normalize(&raw mut y);
    if compare_no_normalize(x, y) >= 0 {
        subtract_digits_(z, x, y);
        return x_negative;
    }
    subtract_digits_(z, y, x);
    !x_negative
}

/// Z := X + 1
#[inline]
pub unsafe fn add_one(mut z: RWDigits, mut x: Digits) {
    let mut carry: usize = 1;
    let mut i: u32 = 0;
    while carry > 0 && i < Digits::len(&raw mut x) {
        let a = digit_add2(Digits::index(&raw mut x, i), carry, &raw mut carry);
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), a);
        i += 1;
    }
    if carry > 0 {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), carry);
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut x) {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), Digits::index(&raw mut x, i));
        i += 1;
    }
    while i < Digits::len(&raw mut z.base) {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), 0);
        i += 1;
    }
}

/// Z := X - 1
#[inline]
pub unsafe fn subtract_one(mut z: RWDigits, mut x: Digits) {
    let mut borrow: usize = 1;
    let mut i: u32 = 0;
    while borrow > 0 {
        let a = digit_sub(Digits::index(&raw mut x, i), borrow, &raw mut borrow);
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), a);
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut x) {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), Digits::index(&raw mut x, i));
        i += 1;
    }
    while i < Digits::len(&raw mut z.base) {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), 0);
        i += 1;
    }
}

/// X += y.
#[inline]
pub unsafe fn add(mut x: RWDigits, y: usize) {
    let mut carry = y;
    let mut i: u32 = 0;
    loop {
        let a =
            digit_add2(WritableDigitReference::to_usize(&mut RWDigits::index(&raw mut x, i)), carry, &raw mut carry);
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut x, i), a);
        i = i.wrapping_add(1);
        if carry == 0 {
            break;
        }
    }
}

/// X -= y.
#[inline]
pub unsafe fn subtract(mut x: RWDigits, y: usize) {
    let mut borrow = y;
    let mut i: u32 = 0;
    loop {
        let a =
            digit_sub(WritableDigitReference::to_usize(&mut RWDigits::index(&raw mut x, i)), borrow, &raw mut borrow);
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut x, i), a);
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
pub unsafe fn multiply_small(z: *mut RWDigits, x: *mut Digits, y: *mut Digits) -> pair<bool, usize> {
    // DCHECK(IsDigitNormalized(X));
    // DCHECK(IsDigitNormalized(Y));
    if Digits::len(x) == 0 || Digits::len(y) == 0 {
        RWDigits::clear(z);
        return pair::with_u1_i32(true, 0);
    }
    if Digits::len(x) < Digits::len(y) {
        swap_mut_3(x, y);
    }
    if Digits::len(y) == 1 {
        let top = multiply_single(*z, *x, Digits::index(y, 0));
        return pair::with_u1(true, top);
    }
    if Digits::len(y) >= KARATSUBA_THRESHOLD {
        return pair::with_u1_i32(false, 0);
    }
    let top = multiply_schoolbook(*z, *x, *y);
    pair::with_u1(true, top)
}

/// Computes Q(uotient) and remainder for A/b, such that
/// Q = (A - remainder) / b, with 0 <= remainder < b.
/// Returns Q's top digit.
/// Q may be the same as A for an in-place division.
#[inline]
pub unsafe fn divide_single(mut q: RWDigits, remainder: *mut usize, mut a: Digits, b: usize) -> usize {
    rt::dcheck!(b != 0);
    rt::dcheck!(Digits::len(&raw mut a) > 0);
    rt::dcheck!(Digits::len(&raw mut q.base) >= Digits::len(&raw mut a));
    let mut rem: usize = 0;
    let length = Digits::len(&raw mut a);
    let mut top: usize;
    if Digits::index(&raw mut a, length.wrapping_sub(1)) >= b {
        rt::dcheck!(Digits::len(&raw mut q.base) >= Digits::len(&raw mut a));
        let mut i = length.wrapping_sub(1);
        top = digit_div(rem, Digits::index(&raw mut a, i), b, &raw mut rem);
        let a_2 = top;
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut q, i), a_2);
        while {
            let v = i;
            i = v.wrapping_sub(1);
            v
        } > 0
        {
            let a_3 = digit_div(rem, Digits::index(&raw mut a, i), b, &raw mut rem);
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut q, i), a_3);
        }
        let mut j = length;
        while j < Digits::len(&raw mut q.base) {
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut q, j), {
                top = 0;
                0
            });
            j += 1;
        }
    } else {
        rt::dcheck!(Digits::len(&raw mut q.base) >= Digits::len(&raw mut a).wrapping_sub(1));
        rem = Digits::index(&raw mut a, length.wrapping_sub(1));
        top = 0;
        let mut i = length.wrapping_sub(2);
        if i >= 0 {
            top = digit_div(rem, Digits::index(&raw mut a, i), b, &raw mut rem);
            let a_2 = top;
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut q, i), a_2);
            while {
                let v = i;
                i = v.wrapping_sub(1);
                v
            } > 0
            {
                let a_3 = digit_div(rem, Digits::index(&raw mut a, i), b, &raw mut rem);
                WritableDigitReference::assign(&mut RWDigits::index(&raw mut q, i), a_3);
            }
        }
        let mut j = length.wrapping_sub(1);
        while j < Digits::len(&raw mut q.base) {
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut q, j), {
                top = 0;
                0
            });
            j += 1;
        }
    }
    *remainder = rem;
    top
}

#[inline]
pub unsafe fn mod_single(mut a: Digits, b: usize) -> usize {
    rt::dcheck!(b != 0);
    rt::dcheck!(Digits::len(&raw mut a) > 0);
    let mut rem: usize = 0;
    let length = Digits::len(&raw mut a);
    if Digits::index(&raw mut a, length.wrapping_sub(1)) >= b {
        let mut i = length;
        while {
            let v = i;
            i = v.wrapping_sub(1);
            v
        } > 0
        {
            digit_div(rem, Digits::index(&raw mut a, i), b, &raw mut rem);
        }
    } else {
        rem = Digits::index(&raw mut a, length.wrapping_sub(1));
        let mut i = length.wrapping_sub(1);
        while {
            let v = i;
            i = v.wrapping_sub(1);
            v
        } > 0
        {
            digit_div(rem, Digits::index(&raw mut a, i), b, &raw mut rem);
        }
    }
    rem
}

/// Q := A / B
#[inline]
pub unsafe fn divide_small(q: *mut RWDigits, a: Digits, b: *mut Digits) -> pair<bool, usize> {
    // DCHECK(IsDigitNormalized(A));
    // DCHECK(IsDigitNormalized(B));
    rt::dcheck!(Digits::len(b) > 0);
    let cmp = compare_no_normalize(a, *b);
    if cmp < 0 {
        RWDigits::clear(q);
        return pair::with_u1_i32(true, 0);
    }
    if cmp == 0 {
        let mut top: usize = 1;
        WritableDigitReference::assign(&mut RWDigits::index(q, 0), 1);
        let mut i: u32 = 1;
        while i < Digits::len(q as *mut Digits) {
            top = 0;
            WritableDigitReference::assign(&mut RWDigits::index(q, i), 0);
            i += 1;
        }
        return pair::with_u1(true, top);
    }
    if Digits::len(b) == 1 {
        let mut remainder: usize = 0;
        let mut top = divide_single(*q, &raw mut remainder, a, Digits::index(b, 0));
        return pair::with_u1(true, top);
    }
    pair::with_u1_i32(false, 0)
}

/// R := A % B
#[inline]
pub unsafe fn modulo_small(r: *mut RWDigits, a: *mut Digits, b: *mut Digits) -> pair<bool, usize> {
    // DCHECK(IsDigitNormalized(A));
    // DCHECK(IsDigitNormalized(B));
    rt::dcheck!(Digits::len(b) > 0);
    let cmp = compare_no_normalize(*a, *b);
    if cmp < 0 {
        let mut top: usize = 0;
        let mut i: u32 = 0;
        while i < Digits::len(a) {
            top = Digits::index(a, i);
            let a_2 = top;
            WritableDigitReference::assign(&mut RWDigits::index(r, i), a_2);
            i += 1;
        }
        let mut i = Digits::len(a);
        while i < Digits::len(r as *mut Digits) {
            top = 0;
            WritableDigitReference::assign(&mut RWDigits::index(r, i), 0);
            i += 1;
        }
        return pair::with_u1(true, top);
    }
    if cmp == 0 {
        RWDigits::clear(r);
        return pair::with_u1_i32(true, 0);
    }
    if Digits::len(b) == 1 {
        let mut top = mod_single(*a, Digits::index(b, 0));
        WritableDigitReference::assign(&mut RWDigits::index(r, 0), top);
        let mut i: u32 = 1;
        while i < Digits::len(r as *mut Digits) {
            top = 0;
            WritableDigitReference::assign(&mut RWDigits::index(r, i), 0);
            i += 1;
        }
        return pair::with_u1(true, top);
    }
    pair::with_u1_i32(false, 0)
}

impl Processor {
    /// Crandall reduction, used by {cached_mod} when the cached divisor is close
    /// enough to a power of the digit base for {c} to be armed.
    #[inline(always)]
    pub unsafe fn cached_mod_fold(this: *mut Self, R: *mut RWDigits, A: *mut Digits, c: usize) -> usize {
        let B = *Self::get_cached_divisor(this);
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
    pub unsafe fn cached_mod(this: *mut Self, r: *mut RWDigits, a: *mut Digits) -> usize {
        let c = Self::get_cached_mod_fold_factor(this);
        if c != 0 {
            // A fold-armed divisor leaves {cached_inverse} allocated but stale; this
            // path never reads it.
            return Self::cached_mod_fold(this, r, a, c);
        }
        let b = Self::get_cached_divisor(this);
        let inv = Self::get_cached_inverse(this);
        let n = Digits::len(b);
        rt::dcheck!(n >= 2);
        rt::dcheck!(n <= Digits::len(a) && Digits::len(a) <= 2u32.wrapping_mul(n));
        rt::dcheck!(Digits::len(inv) == n.wrapping_add(1));
        rt::dcheck!(Digits::len(r as *mut Digits) == n);
        let scratch_space = Digits::len(a).wrapping_add(Digits::len(inv));
        // We rely on {cached_mod_make_inverse} having allocated the scratch space,
        // and on that scratch space being big enough for our needs:
        // Since A.len() <= 2*n and inv.len == n+1, scratch_space == 3n + 1,
        // and {n} is capped by the max cached divisor size.
        const { assert!(Self::SMALL_SCRATCH_SIZE >= Self::MAX_CACHED_MOD_DIVISOR_SIZE * 3 + 1) };
        let mut scratch = Self::get_small_scratch_no_check(this);
        RWDigits::set_len(&raw mut scratch, scratch_space);
        // Perform multiplication with inverse to get an estimated quotient.
        // Q lives at offset 2n; only columns [2n - 2, ...) are needed to
        // recover it. The two skipped columns of carry leave Q at most 1
        // below the true quotient; the correction loop further down recovers
        // the off-by-one.
        let start_position: u32 = 2u32.wrapping_mul(n).wrapping_sub(2);
        if Digits::len(a) >= Digits::len(inv) {
            multiply_special_high(scratch, *a, *inv, start_position);
        } else {
            multiply_special_high(scratch, *inv, *a, start_position);
        }
        let q = RWDigits::add(&raw mut scratch, 2u32.wrapping_mul(n)).base;
        // Perform correction.
        // We don't need to compute the high part of the product because it's
        // identical to A's high part anyway.
        // The length of Q is at least 1 and at most n + 1. The length of B is n.
        let mut product_low = RWDigits::with_src(scratch, 0, n.wrapping_add(1));
        multiply_special_low(product_low, *b, q);
        let borrow = subtract_and_return_borrow(*r, *a, Digits::with_src(product_low.base, 0, n));
        let an: usize = if Digits::len(a) > n { Digits::index(a, n) } else { 0 };
        let mut r_high = an
            .wrapping_sub(WritableDigitReference::to_usize(&mut RWDigits::index(&raw mut product_low, n)))
            .wrapping_sub(borrow);
        if (r_high & (1 << (DIGIT_BITS - 1))) != 0 {
            loop {
                r_high = r_high.wrapping_add(inplace_add_and_return_carry(*r, *b));
                if r_high == 0 {
                    break;
                }
            }
        } else {
            while r_high != 0 || greater_than_or_equal((*r).base, *b) {
                r_high = r_high.wrapping_sub(inplace_sub_and_return_borrow(*r, *b));
            }
        }
        WritableDigitReference::to_usize(&mut RWDigits::index(r, n.wrapping_sub(1)))
    }
}

#[inline]
pub unsafe fn divide_result_length(mut a: Digits, mut b: Digits) -> u32 {
    // DCHECK(kAdvancedAlgorithmsEnabledInLibrary);
    // The Barrett division algorithm needs one extra digit for temporary use.
    let barrett_extra_scratch = if Digits::len(&raw mut b) >= BARRETT_THRESHOLD { 1i32 } else { 0i32 } as u32;
    Digits::len(&raw mut a).wrapping_sub(Digits::len(&raw mut b)).wrapping_add(1).wrapping_add(barrett_extra_scratch)
}

/// The bitwise operations assume that negative BigInts are represented as
/// sign+magnitude. Their behavior depends on the sign of the inputs: negative
/// inputs perform an implicit conversion to two's complement representation.
/// Z := X & Y
#[inline]
pub unsafe fn bitwise_and_pos_pos(mut z: RWDigits, mut x: Digits, mut y: Digits) {
    let pairs = Digits::len(&raw mut x).min(Digits::len(&raw mut y));
    rt::dcheck!(Digits::len(&raw mut z.base) >= pairs);
    let mut i: u32 = 0;
    while i < pairs {
        WritableDigitReference::assign(
            &mut RWDigits::index(&raw mut z, i),
            Digits::index(&raw mut x, i) & Digits::index(&raw mut y, i),
        );
        i += 1;
    }
    while i < Digits::len(&raw mut z.base) {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), 0);
        i += 1;
    }
}

/// Call this for a BigInt x = (magnitude=X, negative=true).
#[inline]
pub unsafe fn bitwise_and_neg_neg(mut z: RWDigits, mut x: Digits, mut y: Digits) {
    // (-x) & (-y) == ~(x-1) & ~(y-1)
    //             == ~((x-1) | (y-1))
    //             == -(((x-1) | (y-1)) + 1)
    let pairs = Digits::len(&raw mut x).min(Digits::len(&raw mut y));
    let mut x_borrow: usize = 1;
    let mut y_borrow: usize = 1;
    let mut i: u32 = 0;
    while i < pairs {
        let a = digit_sub(Digits::index(&raw mut x, i), x_borrow, &raw mut x_borrow)
            | digit_sub(Digits::index(&raw mut y, i), y_borrow, &raw mut y_borrow);
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), a);
        i += 1;
    }
    // (At least) one of the next two loops will perform zero iterations:
    while i < Digits::len(&raw mut x) {
        let a = digit_sub(Digits::index(&raw mut x, i), x_borrow, &raw mut x_borrow);
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), a);
        i += 1;
    }
    while i < Digits::len(&raw mut y) {
        let a = digit_sub(Digits::index(&raw mut y, i), y_borrow, &raw mut y_borrow);
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), a);
        i += 1;
    }
    rt::dcheck!(x_borrow == 0);
    rt::dcheck!(y_borrow == 0);
    while i < Digits::len(&raw mut z.base) {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), 0);
        i += 1;
    }
    add(z, 1);
}

/// Positive X, negative Y. Callers must swap arguments as needed.
#[inline]
pub unsafe fn bitwise_and_pos_neg(mut z: RWDigits, mut x: Digits, mut y: Digits) {
    // x & (-y) == x & ~(y-1)
    let pairs = Digits::len(&raw mut x).min(Digits::len(&raw mut y));
    let mut borrow: usize = 1;
    let mut i: u32 = 0;
    while i < pairs {
        let a = Digits::index(&raw mut x, i) & !digit_sub(Digits::index(&raw mut y, i), borrow, &raw mut borrow);
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), a);
        i += 1;
    }
    while i < Digits::len(&raw mut x) {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), Digits::index(&raw mut x, i));
        i += 1;
    }
    while i < Digits::len(&raw mut z.base) {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), 0);
        i += 1;
    }
}

#[inline]
pub unsafe fn bitwise_or_pos_pos(mut z: RWDigits, mut x: Digits, mut y: Digits) {
    let pairs = Digits::len(&raw mut x).min(Digits::len(&raw mut y));
    let mut i: u32 = 0;
    while i < pairs {
        WritableDigitReference::assign(
            &mut RWDigits::index(&raw mut z, i),
            Digits::index(&raw mut x, i) | Digits::index(&raw mut y, i),
        );
        i += 1;
    }
    // (At least) one of the next two loops will perform zero iterations:
    while i < Digits::len(&raw mut x) {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), Digits::index(&raw mut x, i));
        i += 1;
    }
    while i < Digits::len(&raw mut y) {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), Digits::index(&raw mut y, i));
        i += 1;
    }
    while i < Digits::len(&raw mut z.base) {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), 0);
        i += 1;
    }
}

#[inline]
pub unsafe fn bitwise_or_neg_neg(mut z: RWDigits, mut x: Digits, mut y: Digits) {
    // (-x) | (-y) == ~(x-1) | ~(y-1)
    //             == ~((x-1) & (y-1))
    //             == -(((x-1) & (y-1)) + 1)
    let pairs = Digits::len(&raw mut x).min(Digits::len(&raw mut y));
    let mut x_borrow: usize = 1;
    let mut y_borrow: usize = 1;
    let mut i: u32 = 0;
    while i < pairs {
        let a = digit_sub(Digits::index(&raw mut x, i), x_borrow, &raw mut x_borrow)
            & digit_sub(Digits::index(&raw mut y, i), y_borrow, &raw mut y_borrow);
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), a);
        i += 1;
    }
    // Any leftover borrows don't matter, the '&' would drop them anyway.
    while i < Digits::len(&raw mut z.base) {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), 0);
        i += 1;
    }
    add(z, 1);
}

#[inline]
pub unsafe fn bitwise_or_pos_neg(mut z: RWDigits, mut x: Digits, mut y: Digits) {
    // x | (-y) == x | ~(y-1) == ~((y-1) &~ x) == -(((y-1) &~ x) + 1)
    let pairs = Digits::len(&raw mut x).min(Digits::len(&raw mut y));
    let mut borrow: usize = 1;
    let mut i: u32 = 0;
    while i < pairs {
        let a = digit_sub(Digits::index(&raw mut y, i), borrow, &raw mut borrow) & !Digits::index(&raw mut x, i);
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), a);
        i += 1;
    }
    while i < Digits::len(&raw mut y) {
        let a = digit_sub(Digits::index(&raw mut y, i), borrow, &raw mut borrow);
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), a);
        i += 1;
    }
    rt::dcheck!(borrow == 0);
    while i < Digits::len(&raw mut z.base) {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), 0);
        i += 1;
    }
    add(z, 1);
}

#[inline]
pub unsafe fn bitwise_xor_pos_pos(mut z: RWDigits, mut x: Digits, mut y: Digits) {
    let mut pairs = Digits::len(&raw mut x);
    if Digits::len(&raw mut y) < Digits::len(&raw mut x) {
        swap_mut_3(&raw mut x, &raw mut y);
        pairs = Digits::len(&raw mut x);
    }
    rt::dcheck!(Digits::len(&raw mut x) <= Digits::len(&raw mut y));
    let mut i: u32 = 0;
    while i < pairs {
        WritableDigitReference::assign(
            &mut RWDigits::index(&raw mut z, i),
            Digits::index(&raw mut x, i) ^ Digits::index(&raw mut y, i),
        );
        i += 1;
    }
    while i < Digits::len(&raw mut y) {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), Digits::index(&raw mut y, i));
        i += 1;
    }
    while i < Digits::len(&raw mut z.base) {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), 0);
        i += 1;
    }
}

#[inline]
pub unsafe fn bitwise_xor_neg_neg(mut z: RWDigits, mut x: Digits, mut y: Digits) {
    // (-x) ^ (-y) == ~(x-1) ^ ~(y-1) == (x-1) ^ (y-1)
    let pairs = Digits::len(&raw mut x).min(Digits::len(&raw mut y));
    let mut x_borrow: usize = 1;
    let mut y_borrow: usize = 1;
    let mut i: u32 = 0;
    while i < pairs {
        let a = digit_sub(Digits::index(&raw mut x, i), x_borrow, &raw mut x_borrow)
            ^ digit_sub(Digits::index(&raw mut y, i), y_borrow, &raw mut y_borrow);
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), a);
        i += 1;
    }
    // (At least) one of the next two loops will perform zero iterations:
    while i < Digits::len(&raw mut x) {
        let a = digit_sub(Digits::index(&raw mut x, i), x_borrow, &raw mut x_borrow);
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), a);
        i += 1;
    }
    while i < Digits::len(&raw mut y) {
        let a = digit_sub(Digits::index(&raw mut y, i), y_borrow, &raw mut y_borrow);
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), a);
        i += 1;
    }
    rt::dcheck!(x_borrow == 0);
    rt::dcheck!(y_borrow == 0);
    while i < Digits::len(&raw mut z.base) {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), 0);
        i += 1;
    }
}

#[inline]
pub unsafe fn bitwise_xor_pos_neg(mut z: RWDigits, mut x: Digits, mut y: Digits) {
    // x ^ (-y) == x ^ ~(y-1) == ~(x ^ (y-1)) == -((x ^ (y-1)) + 1)
    let pairs = Digits::len(&raw mut x).min(Digits::len(&raw mut y));
    let mut borrow: usize = 1;
    let mut i: u32 = 0;
    while i < pairs {
        let a = Digits::index(&raw mut x, i) ^ digit_sub(Digits::index(&raw mut y, i), borrow, &raw mut borrow);
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), a);
        i += 1;
    }
    // (At least) one of the next two loops will perform zero iterations:
    while i < Digits::len(&raw mut x) {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), Digits::index(&raw mut x, i));
        i += 1;
    }
    while i < Digits::len(&raw mut y) {
        let a = digit_sub(Digits::index(&raw mut y, i), borrow, &raw mut borrow);
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), a);
        i += 1;
    }
    rt::dcheck!(borrow == 0);
    while i < Digits::len(&raw mut z.base) {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), 0);
        i += 1;
    }
    add(z, 1);
}

#[inline]
pub unsafe fn left_shift(mut z: RWDigits, mut x: Digits, shift: usize) {
    let digit_shift = (shift / DIGIT_BITS as usize) as u32;
    let bits_shift = (shift % DIGIT_BITS as usize) as i32;
    let mut i: u32 = 0;
    while i < digit_shift {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), 0);
        i += 1;
    }
    if bits_shift == 0 {
        while i < Digits::len(&raw mut x).wrapping_add(digit_shift) {
            WritableDigitReference::assign(
                &mut RWDigits::index(&raw mut z, i),
                Digits::index(&raw mut x, i.wrapping_sub(digit_shift)),
            );
            i += 1;
        }
        while i < Digits::len(&raw mut z.base) {
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), 0);
            i += 1;
        }
    } else {
        let mut carry: usize = 0;
        while i < Digits::len(&raw mut x).wrapping_add(digit_shift) {
            let d = Digits::index(&raw mut x, i.wrapping_sub(digit_shift));
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), (d << bits_shift) | carry);
            carry = d >> (DIGIT_BITS - bits_shift);
            i += 1;
        }
        if carry != 0 {
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), carry);
            i = i.wrapping_add(1);
        }
        while i < Digits::len(&raw mut z.base) {
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), 0);
            i += 1;
        }
    }
}

#[inline]
pub unsafe fn right_shift(mut z: RWDigits, mut x: Digits, shift: usize, state: *const RightShiftState) {
    let digit_shift = (shift / DIGIT_BITS as usize) as u32;
    let bits_shift = (shift % DIGIT_BITS as usize) as i32;
    let mut i: u32 = 0;
    if bits_shift == 0 {
        while i < Digits::len(&raw mut x).wrapping_sub(digit_shift) {
            WritableDigitReference::assign(
                &mut RWDigits::index(&raw mut z, i),
                Digits::index(&raw mut x, i.wrapping_add(digit_shift)),
            );
            i += 1;
        }
    } else {
        let mut carry = Digits::index(&raw mut x, digit_shift) >> bits_shift;
        while i < Digits::len(&raw mut x).wrapping_sub(digit_shift).wrapping_sub(1) {
            let d = Digits::index(&raw mut x, i.wrapping_add(digit_shift).wrapping_add(1));
            WritableDigitReference::assign(
                &mut RWDigits::index(&raw mut z, i),
                (d << (DIGIT_BITS - bits_shift)) | carry,
            );
            carry = d >> bits_shift;
            i += 1;
        }
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), carry);
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut z.base) {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), 0);
        i += 1;
    }
    if (*state).must_round_down {
        // Rounding down (a negative value) means adding one to
        // its absolute value. This cannot overflow.
        add(z, 1);
    }
}

#[inline]
pub unsafe fn right_shift_result_length(mut x: Digits, x_sign: bool, shift: usize, state: *mut RightShiftState) -> u32 {
    let digit_shift = (shift / DIGIT_BITS as usize) as u32;
    let bits_shift = (shift % DIGIT_BITS as usize) as i32;
    if Digits::len(&raw mut x) <= digit_shift {
        return 0;
    }
    let mut result_length = Digits::len(&raw mut x).wrapping_sub(digit_shift);
    // For negative numbers, round down if any bit was shifted out (so that e.g.
    // -5n >> 1n == -3n and not -2n). Check now whether this will happen and
    // whether it can cause overflow into a new digit.
    let mut must_round_down = false;
    if x_sign {
        let mask: usize = (1usize << bits_shift).wrapping_sub(1);
        if (Digits::index(&raw mut x, digit_shift) & mask) != 0 {
            must_round_down = true;
        } else {
            for i in 0..digit_shift {
                if Digits::index(&raw mut x, i) != 0 {
                    must_round_down = true;
                    break;
                }
            }
        }
    }
    // If bits_shift is non-zero, it frees up bits, preventing overflow.
    if must_round_down && bits_shift == 0 {
        // Overflow cannot happen if the most significant digit has unset bits.
        let rounding_can_overflow = digit_ismax(Digits::msd(&raw mut x));
        if rounding_can_overflow {
            result_length = result_length.wrapping_add(1);
        }
    }
    if !state.is_null() {
        rt::dcheck!(!must_round_down || x_sign);
        (*state).must_round_down = must_round_down;
    }
    result_length
}

/// Z := (least significant n bits of X).
#[inline]
pub unsafe fn truncate_to_n_bits(mut z: RWDigits, mut x: Digits, n: u32) {
    let digits = div_ceil!(n);
    let bits = (n % DIGIT_BITS as u32) as i32;
    // Copy all digits except the MSD.
    let last = digits - 1;
    for i in 0..last {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), Digits::index(&raw mut x, i));
    }
    // The MSD might contain extra bits that we don't want.
    let mut msd = Digits::index(&raw mut x, last);
    if bits != 0 {
        let drop_ = DIGIT_BITS - bits;
        msd = (msd << drop_) >> drop_;
    }
    WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, last), msd);
}

/// Z := 2**n - (least significant n bits of X).
#[inline]
pub unsafe fn truncate_and_sub_from_power_of_two(mut z: RWDigits, mut x: Digits, n: u32) {
    let digits = div_ceil!(n);
    let bits = (n % DIGIT_BITS as u32) as i32;
    // Process all digits except the MSD. Take X's digits, then simulate leading
    // zeroes.
    let last = digits - 1;
    let have_x = last.min(Digits::len(&raw mut x));
    let mut borrow: usize = 0;
    let mut i: u32 = 0;
    while i < have_x {
        let a = digit_sub2(0, Digits::index(&raw mut x, i), borrow, &raw mut borrow);
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), a);
        i += 1;
    }
    while i < last {
        let a = digit_sub(0, borrow, &raw mut borrow);
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), a);
        i += 1;
    }
    // The MSD might contain extra bits that we don't want.
    let mut msd: usize = if last < Digits::len(&raw mut x) { Digits::index(&raw mut x, last) } else { 0 };
    if bits == 0 {
        let a = digit_sub2(0, msd, borrow, &raw mut borrow);
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, last), a);
    } else {
        let drop_ = DIGIT_BITS - bits;
        msd = (msd << drop_) >> drop_;
        let minuend_msd: usize = 1 << bits;
        let result_msd = digit_sub2(minuend_msd, msd, borrow, &raw mut borrow);
        rt::dcheck!(borrow == 0); // result < 2^n.
        // If all subtracted bits were zero, we have to get rid of the
        // materialized minuend_msd again.
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, last), result_msd & (minuend_msd - 1));
    }
}

/// Z := (least significant n bits of X, interpreted as a signed n-bit integer).
/// Returns true if the result is negative; Z will hold the absolute value.
#[inline]
pub unsafe fn as_int_n(z: RWDigits, mut x: Digits, x_negative: bool, n: u32) -> bool {
    rt::dcheck!(Digits::len(&raw mut x) > 0);
    rt::dcheck!(n > 0);
    rt::dcheck!(as_int_n_result_length(x, x_negative, n) > 0);
    let needed_digits = div_ceil!(n);
    let top_digit = Digits::index(&raw mut x, needed_digits - 1);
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
        if Digits::index(&raw mut x, i as u32) != 0 {
            return false;
        }
        i -= 1;
    }
    true
}

/// Returns -1 if this "asIntN" operation would be a no-op.
/// Returns -1 when the operation would return X unchanged.
#[inline]
pub unsafe fn as_int_n_result_length(mut x: Digits, x_negative: bool, n: u32) -> i32 {
    let needed_digits = div_ceil!(n);
    // Generally: decide based on number of digits, and bits in the top digit.
    if Digits::len(&raw mut x) < needed_digits {
        return -1;
    }
    if Digits::len(&raw mut x) > needed_digits {
        return needed_digits as i32;
    }
    let top_digit = Digits::index(&raw mut x, needed_digits - 1);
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
        if Digits::index(&raw mut x, i as u32) != 0 {
            return needed_digits as i32;
        }
        i -= 1;
    }
    -1
}

/// Returns -1 if this "asUintN" operation would be a no-op.
/// Returns -1 when the operation would return X unchanged.
#[inline]
pub unsafe fn as_uint_n_pos_result_length(mut x: Digits, n: u32) -> i32 {
    let needed_digits = div_ceil!(n);
    if Digits::len(&raw mut x) < needed_digits {
        return -1;
    }
    if Digits::len(&raw mut x) > needed_digits {
        return needed_digits as i32;
    }
    let bits_in_top_digit = (n % DIGIT_BITS as u32) as i32;
    if bits_in_top_digit == 0 {
        return -1;
    }
    let top_digit = Digits::index(&raw mut x, needed_digits - 1);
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
