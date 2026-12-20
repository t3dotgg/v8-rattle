// Copyright 2022 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/coverage.cc, third_party/fuzztest/src/fuzztest/internal/coverage.h

use crate::imports::{
    abort, aligned_alloc, ctor_i8_ptr_i32_i8_ptr, pthread_attr_destroy, pthread_attr_getstack, pthread_getattr_np,
    pthread_self,
};
use crate::lib::__algorithm::count::count_u8_ptr_i32;
use crate::lib::__algorithm::fill::fill_u8_ptr_i32;
use crate::lib::__memory::align::align;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::str_format_internal_FormatSpecTemplate_9b98b;
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::lib::x86_64_linux_gnu::bits::pthreadtypes::pthread_attr_t;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::FPrintF_isize_usize;
use crate::third_party::fuzztest::src::fuzztest::internal::logging::GetStderr;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::TablesOfRecentCompares;

// IMPORTANT: Almost all functions (e.g. Update()) in this file will
// be called during coverage instrumentation callbacks.
//
// AVOID LIBRARY FUNCTION CALLS from here:
// Library functions can be instrumented, which cause reentrancy issues.

/// We use this function in instrumentation callbacks instead of library
/// functions (like `absl::bit_width`) in order to avoid having potentially
/// instrumented code in the callback.
#[inline]
pub unsafe fn BitWidth(x: u8) -> u8 { (if x == 0 { 0i32 } else { 8i32.wrapping_sub(rt::clz(x as u32)) }) as u8 }

pub static execution_coverage_instance: rt::Global<*mut ExecutionCoverage> =
    rt::Global::new(std::ptr::null_mut::<ExecutionCoverage>());

/// Set the singleton ExecutionCoverage object.
pub unsafe fn SetExecutionCoverage(value: *mut ExecutionCoverage) { *execution_coverage_instance.p() = value; }

/// Returns the singleton ExecutionCoverage object.
pub unsafe fn GetExecutionCoverage() -> *mut ExecutionCoverage { *execution_coverage_instance.p() }

impl ExecutionCoverage {
    /// Try update comparison coverage score.
    /// If a higher score is found, set new_cmp_ to be mark a new coverage.
    pub unsafe fn UpdateCmpMap(this: *mut Self, mut index: usize, hamming_dist: u8, absolute_dist: u8) {
        index = index % Self::kCmpCovMapSize;
        // Normalize counter value with log2 to reduce corpus size.
        let p_1 = (&raw mut (*this).new_cmp_counter_map_ as *mut u8).add(index);
        *p_1 = (*p_1).wrapping_add(1);
        let bucketized_counter = BitWidth(*p_1);
        if bucketized_counter > (*(&raw mut (*this).max_cmp_map_ as *mut ExecutionCoverage_CmpScore).add(index)).counter
        {
            (*(&raw mut (*this).max_cmp_map_ as *mut ExecutionCoverage_CmpScore).add(index)).counter =
                bucketized_counter;
            (*(&raw mut (*this).max_cmp_map_ as *mut ExecutionCoverage_CmpScore).add(index)).hamming = hamming_dist;
            (*(&raw mut (*this).max_cmp_map_ as *mut ExecutionCoverage_CmpScore).add(index)).absolute = absolute_dist;
            Self::SetNewCoverage(this, true);
        } else if bucketized_counter
            == (*(&raw mut (*this).max_cmp_map_ as *mut ExecutionCoverage_CmpScore).add(index)).counter
        {
            if (*(&raw mut (*this).max_cmp_map_ as *mut ExecutionCoverage_CmpScore).add(index)).hamming < hamming_dist {
                Self::SetNewCoverage(this, true);
                (*(&raw mut (*this).max_cmp_map_ as *mut ExecutionCoverage_CmpScore).add(index)).hamming = hamming_dist;
            }
            if (*(&raw mut (*this).max_cmp_map_ as *mut ExecutionCoverage_CmpScore).add(index)).absolute < absolute_dist
            {
                Self::SetNewCoverage(this, true);
                (*(&raw mut (*this).max_cmp_map_ as *mut ExecutionCoverage_CmpScore).add(index)).absolute =
                    absolute_dist;
            }
        }
    }

    /// Update the PC->max stack usage map for `PC`.
    /// It compares the current stack frame against the stack frame specified in
    /// `test_thread_stack`. Only applies to the thread that sets
    /// `test_thread_stack` and it is a noop on other threads.
    pub unsafe fn UpdateMaxStack(this: *mut Self, PC: usize) {
        let stack: *mut __Cr_optional_15d95<ThreadStackInfo> = ExecutionCoverage_test_thread_stack.p();
        if !__Cr_optional_15d95::<ThreadStackInfo>::__Cr_to_bool_const_7821f(stack)
            || (*__Cr_optional_15d95::<ThreadStackInfo>::__Cr_op_arrow_35013(stack))
                .stack_frame_before_calling_property_function
                .is_null()
            || (*__Cr_optional_15d95::<ThreadStackInfo>::__Cr_op_arrow_35013(stack)).allocated_stack_region_size == 0
        {
            // No stack info.
            return;
        }
        // Avoid reentrancy here. Code below could trigger reentrancy and if we don't
        // stop it we could easily cause an infinite recursion.
        // We only allow a single call to `UpdateMaxStack` per thread.
        if *ExecutionCoverage_UpdateMaxStack_updating_max_stack.p() {
            // Already updating up the stack.
            return;
        }
        // Mark as updating for nested calls.
        *ExecutionCoverage_UpdateMaxStack_updating_max_stack.p() = true;
        // Reset back to !updating on any exit path.
        let mut reset = rt::room!(ExecutionCoverage_UpdateMaxStack_Reset);
        let _reset = rt::guard(&raw mut reset);
        let this_frame = Self::GetCurrentStackFrame() as *const i8;
        if this_frame
            < (*__Cr_optional_15d95::<ThreadStackInfo>::__Cr_op_arrow_35013(stack)).allocated_stack_region_start
            || (*__Cr_optional_15d95::<ThreadStackInfo>::__Cr_op_arrow_35013(stack))
                .allocated_stack_region_start
                .add((*__Cr_optional_15d95::<ThreadStackInfo>::__Cr_op_arrow_35013(stack)).allocated_stack_region_size)
                <= this_frame
        {
            // The current stack frame pointer is outside the known thread stack.
            // This is either not the right thread, or we are running under a different
            // stack (eg signal handler in an alt stack).
            return;
        }
        let this_stack: isize = rt::ptr_diff(
            (*__Cr_optional_15d95::<ThreadStackInfo>::__Cr_op_arrow_35013(stack))
                .stack_frame_before_calling_property_function,
            this_frame,
        );
        // Hash to use more of the map array. The PC is normally aligned which mean
        // the lower bits are zero. By hashing we put some entropy on those bits.
        let mix_or = ExecutionCoverage_UpdateMaxStack_Lambda { _empty: 0 };
        let index =
            ExecutionCoverage_UpdateMaxStack_Lambda::call(&raw const mix_or, PC.wrapping_mul(0x9ddfea08eb382d69))
                % Self::kMaxStackMapSize;
        if this_stack > *(&raw mut (*this).max_stack_map_ as *mut u32).add(index) as isize {
            *(&raw mut (*this).max_stack_map_ as *mut u32).add(index) = this_stack as u32;
            // Reaching a new max on any PC is new coverage.
            Self::SetNewCoverage(this, true);
            // Keep the total max for stats.
            if this_stack > (*this).max_stack_recorded_ {
                (*this).max_stack_recorded_ = this_stack;
            }
            if Self::StackLimit(this) > 0 && this_stack as usize > Self::StackLimit(this) {
                FPrintF_isize_usize(GetStderr(), &str_format_internal_FormatSpecTemplate_9b98b::<655355, 655355>::new(c"[!] Code under test used %d bytes of stack. Configured limit is %d. You can change the limit by specifying --stack_limit_kb flag.\n".as_ptr()), &raw const this_stack, &Self::StackLimit(this));
                abort();
            }
        }
    }
}

/// Avoid reentrancy here. Code below could trigger reentrancy and if we don't
/// stop it we could easily cause an infinite recursion.
/// We only allow a single call to `UpdateMaxStack` per thread.
rt::thread_local! { pub static ExecutionCoverage_UpdateMaxStack_updating_max_stack: bool; }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionCoverage_UpdateMaxStack_Reset {
    pub _empty: u8,
}

impl rt::Destroy for ExecutionCoverage_UpdateMaxStack_Reset {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExecutionCoverage_UpdateMaxStack_Reset) {
        ExecutionCoverage_UpdateMaxStack_Reset::dtor(this)
    }
}

impl ExecutionCoverage_UpdateMaxStack_Reset {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *ExecutionCoverage_UpdateMaxStack_updating_max_stack.p() = false; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionCoverage_UpdateMaxStack_Lambda {
    pub _empty: u8,
}

impl ExecutionCoverage_UpdateMaxStack_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, x: usize) -> usize { x ^ (x >> 32) }
}

pub const kVectorSize: usize = size_of::<rt::Vector<u8, 64>>();

pub unsafe fn UpdateVectorized(
    mut execution_data: *const u8,
    mut corpus_data: *mut u8,
    mut size: usize,
    offset_to_align: usize,
) -> bool {
    {
        rt::temp!(t_1, LogMessageFatal);
        if size < kVectorSize {
            ctor_i8_ptr_i32_i8_ptr(
                t_1.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/coverage.cc".as_ptr(),
                206,
                c"size >= kVectorSize".as_ptr(),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<40>(
                LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                c"size cannot be smaller than block size!".as_ptr() as *const [i8; 40],
            ));
        }
    }
    // Avoid collapsing the "greater than" vector until the end.
    let mut any_greater: rt::Vector<u8, 64> = rt::zeroed!(rt::Vector<u8, 64>);
    // When aligned, just cast. This generates an aligned instruction.
    // When unaligned, go through memcpy. This generates a slower unaligned
    // instruction.
    let read = UpdateVectorized_Lambda_215 { _empty: 0 };
    let write = UpdateVectorized_Lambda_225 { _empty: 0 };
    // We don't care about potential ABI change since all of this has internal
    // linkage. Silence the warning.

    let merge_data = UpdateVectorized_Lambda_238 {
        read: &raw const read,
        execution_data: &raw mut execution_data,
        corpus_data: &raw mut corpus_data,
        write: &raw const write,
        any_greater: &raw mut any_greater,
    };
    // Merge every sizeof(Vector) chunks.
    // We read the first and last blocks with unaligned reads.
    // The rest we make sure that memory is properly aligned and use the faster
    // aligned operations. There will be overlap between the two parts, but the
    // merge is idempotent.

    UpdateVectorized_Lambda_238::call_false_type(
        &raw const merge_data,
        integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
    );
    execution_data = execution_data.add(offset_to_align);
    corpus_data = corpus_data.add(offset_to_align);
    size = size.wrapping_sub(offset_to_align);
    while size > kVectorSize {
        UpdateVectorized_Lambda_238::call_true_type(
            &raw const merge_data,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
        size = size.wrapping_sub(kVectorSize);
        execution_data = execution_data.add(kVectorSize);
        corpus_data = corpus_data.add(kVectorSize);
    }
    execution_data = execution_data.add(size).offset((kVectorSize as isize).wrapping_neg());
    corpus_data = corpus_data.add(size).offset((kVectorSize as isize).wrapping_neg());
    UpdateVectorized_Lambda_238::call_false_type(
        &raw const merge_data,
        integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
    );
    // If any position has a bit on, we updated something.
    for i in 0..size_of::<rt::Vector<u8, 64>>() {
        if rt::vector::get(any_greater, i as isize) != 0 {
            return true;
        }
    }
    false
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdateVectorized_Lambda_215 {
    pub _empty: u8,
}

impl UpdateVectorized_Lambda_215 {
    #[inline]
    pub unsafe fn call_false_type(
        this: *const Self,
        p: *const u8,
        aligned: integral_constant<bool>,
    ) -> rt::Vector<u8, 64> {
        let mut v = rt::zeroed!(rt::Vector<u8, 64>);
        rt::memcpy_inline(&raw mut v as *mut rt::c_void, p as *const rt::c_void, size_of::<rt::Vector<u8, 64>>());
        v
    }

    #[inline]
    pub unsafe fn call_true_type(
        this: *const Self,
        p: *const u8,
        aligned: integral_constant<bool>,
    ) -> rt::Vector<u8, 64> {
        *(p as *const rt::Vector<u8, 64>)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdateVectorized_Lambda_225 {
    pub _empty: u8,
}

impl UpdateVectorized_Lambda_225 {
    #[inline]
    pub unsafe fn call_false_type(
        this: *const Self,
        p: *mut u8,
        mut v: rt::Vector<u8, 64>,
        aligned: integral_constant<bool>,
    ) {
        rt::memcpy_inline(p as *mut rt::c_void, &raw mut v as *const rt::c_void, size_of::<rt::Vector<u8, 64>>());
    }

    #[inline]
    pub unsafe fn call_true_type(
        this: *const Self,
        p: *mut u8,
        v: rt::Vector<u8, 64>,
        aligned: integral_constant<bool>,
    ) {
        *(p as *mut rt::Vector<u8, 64>) = v;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdateVectorized_Lambda_238 {
    pub read: *const UpdateVectorized_Lambda_215,
    pub execution_data: *mut *const u8,
    pub corpus_data: *mut *mut u8,
    pub write: *const UpdateVectorized_Lambda_225,
    pub any_greater: *mut rt::Vector<u8, 64>,
}

impl UpdateVectorized_Lambda_238 {
    #[inline]
    pub unsafe fn call_false_type(this: *const Self, aligned: integral_constant<bool>) {
        let execution_v = UpdateVectorized_Lambda_215::call_false_type((*this).read, *(*this).execution_data, aligned);
        let corpus_v = UpdateVectorized_Lambda_215::call_false_type((*this).read, *(*this).corpus_data, aligned);
        // Normalize counter value with log2 to reduce corpus size.
        // Approximation for `bit_width(execution_v) > bit_width(corpus_v)`:
        // When the above comparison returns true, this comparison may not be
        // true; But when this comparison is true, the above comparison must be
        // true.
        let max_v: rt::Vector<u8, 64> = rt::vector::select(
            rt::vector::ge(execution_v >> rt::vector::splat::<u8, 64>(1), corpus_v),
            execution_v,
            corpus_v,
        );
        UpdateVectorized_Lambda_225::call_false_type((*this).write, *(*this).corpus_data, max_v, aligned);
        *(*this).any_greater = *(*this).any_greater | (max_v ^ corpus_v);
    }

    #[inline]
    pub unsafe fn call_true_type(this: *const Self, aligned: integral_constant<bool>) {
        let execution_v = UpdateVectorized_Lambda_215::call_true_type((*this).read, *(*this).execution_data, aligned);
        let corpus_v = UpdateVectorized_Lambda_215::call_true_type((*this).read, *(*this).corpus_data, aligned);
        // Normalize counter value with log2 to reduce corpus size.
        // Approximation for `bit_width(execution_v) > bit_width(corpus_v)`:
        // When the above comparison returns true, this comparison may not be
        // true; But when this comparison is true, the above comparison must be
        // true.
        let max_v: rt::Vector<u8, 64> = rt::vector::select(
            rt::vector::ge(execution_v >> rt::vector::splat::<u8, 64>(1), corpus_v),
            execution_v,
            corpus_v,
        );
        UpdateVectorized_Lambda_225::call_true_type((*this).write, *(*this).corpus_data, max_v, aligned);
        *(*this).any_greater = *(*this).any_greater | (max_v ^ corpus_v);
    }
}

impl CorpusCoverage {
    /// Creates initial blank coverage state with `map_size` counters. The map
    /// contains one counter per edge.
    pub unsafe fn ctor(this: *mut Self, mut map_size: usize) {
        let alignment: usize = 64;
        // Round up to a multiple of alignment.
        map_size = map_size.wrapping_add(alignment.wrapping_sub(1));
        map_size = map_size.wrapping_sub(rt::rem(map_size, alignment));
        // And allocate an extra step to make sure the alignment logic has the
        // necessary space.
        map_size = map_size.wrapping_add(alignment);
        (*this).corpus_map_size_ = map_size;
        (*this).corpus_map_ = aligned_alloc(alignment, map_size) as *mut u8;
        fill_u8_ptr_i32((*this).corpus_map_, (*this).corpus_map_.add((*this).corpus_map_size_), &0);
    }

    pub unsafe fn dtor(this: *mut Self) { rt::free((*this).corpus_map_ as *mut rt::c_void); }

    /// Merges `execution_coverage` into corpus coverage. Returns true if new
    /// coverage was triggered.
    pub unsafe fn Update(this: *mut Self, execution_coverage: *mut ExecutionCoverage) -> bool {
        let execution_map = ExecutionCoverage::GetCounterMap(execution_coverage);
        // Note: corpus_map_size_ will be larger than execution_map.size().
        // See the constructor for more details.
        {
            rt::temp!(t_1, LogMessageFatal);
            if execution_map.size() > (*this).corpus_map_size_ {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/coverage.cc".as_ptr(),
                    308,
                    c"execution_map.size() <= corpus_map_size_".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<19>(
                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                    c"Map size mismatch.".as_ptr() as *const [i8; 19],
                ));
            }
        }
        // Calculate the offset required to align `p` to alignof(Vector).
        let mut p = execution_map.data() as *mut rt::c_void;
        let mut space = execution_map.size();
        // If we can't align, then the buffer is too small and we don't need to use
        // vectorization.
        if !align(64, size_of::<rt::Vector<u8, 64>>(), &raw mut p, &raw mut space).is_null() {
            let offset_to_align = execution_map.size().wrapping_sub(space);
            // Align the corpus to the same alignemnt as execution_data (relative to
            // alignof(Vector)). This makes it simpler to apply the same kinds of
            // reads on both. We skip some bytes in corpus_data, which is fine, since
            // we overallocated for this purpose.
            let corpus_data = (*this).corpus_map_.add(64usize.wrapping_sub(offset_to_align));
            return UpdateVectorized(execution_map.data(), corpus_data, execution_map.size(), offset_to_align)
                || ExecutionCoverage::NewCoverageFound(execution_coverage);
        }
        let mut new_coverage = false;
        for i in 0..execution_map.size() {
            let bucketized_counter = BitWidth(*execution_map.absl_op_index_usize_const_7bb61(i));
            if bucketized_counter != 0 {
                if *(*this).corpus_map_.add(i) < bucketized_counter {
                    *(*this).corpus_map_.add(i) = bucketized_counter;
                    new_coverage = true;
                }
            }
        }
        new_coverage || ExecutionCoverage::NewCoverageFound(execution_coverage)
    }
}

// Coverage interface.
//
// We rely on SanitizerCoverage instrumentation for coverage feedback:
// https://clang.llvm.org/docs/SanitizerCoverage.html
//
// Currently, we use the inline counters feature of SanCov. To enable the
// instrumentation, we need to compile with:
//
//   -fsanitize-coverage=inline-8bit-counters
//
// This will create a 8-bit counter for each edge in the code.

/// Stack information for a thread under test.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadStackInfo {
    /// Stack allocated for the running thread.
    /// Frame pointers are compared against it to make sure we are still in the
    /// same stack. In some cases, like signal handlers, we might be using a
    /// different stack.
    pub allocated_stack_region_start: *const i8,
    pub allocated_stack_region_size: usize,
    /// The stack frame just before calling into the property function. Used as a
    /// the baseline for stack usage calculation.
    pub stack_frame_before_calling_property_function: *const i8,
}

impl ThreadStackInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            allocated_stack_region_start: std::ptr::null::<i8>(),
            allocated_stack_region_size: 0,
            stack_frame_before_calling_property_function: std::ptr::null::<i8>(),
        }
    }
}

/// Represents the coverage information generated by the SanitizerCoverage
/// instrumentation. Used for storing the coverage of a single input's execution.
///
/// The counters are non-atomic. Race conditions are ignored. As well as
/// overflows. Single threaded processes are more ideal for tests.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionCoverage {
    /// 8-bit counters map, records the hit of edges.
    pub counter_map_: Span<u8, *mut u8>,
    pub new_cmp_counter_map_: [u8; ExecutionCoverage::kCmpCovMapSize],
    /// Temporary map storing the hit counts of cmps for a target run.
    pub max_cmp_map_: [ExecutionCoverage_CmpScore; ExecutionCoverage::kCmpCovMapSize],
    /// The watermark of stack usage observed on the test thread while tracing is
    /// enabled.
    pub max_stack_recorded_: isize,
    /// 0 means no limit.
    pub stack_limit_: usize,
    pub max_stack_map_: [u32; ExecutionCoverage::kMaxStackMapSize],
    /// Flag marking new coverage of any kind.
    pub new_coverage_: bool,
    pub tables_of_recent_compares_: TablesOfRecentCompares,
    pub is_tracing_: bool,
}

impl ExecutionCoverage {
    /// Returns a view to the counter map.
    #[inline]
    pub unsafe fn GetCounterMap(this: *const Self) -> Span<u8, *mut u8> { (*this).counter_map_ }

    /// Clears the counter map state and cmp/memcmp coverage states.
    /// Not clearing tables_of_recent_compares_, this might introduce some
    /// false positives in the dictionary, but the probability is low
    /// from theory and experiments.
    #[inline]
    pub unsafe fn ResetState(this: *mut Self) {
        rt::memset_inline(&raw mut (*this).new_cmp_counter_map_ as *mut rt::c_void, 0i32, Self::kCmpCovMapSize);
        rt::memset((*this).counter_map_.data() as *mut rt::c_void, 0i32, (*this).counter_map_.size());
        Self::SetNewCoverage(this, false);
        (*this).max_stack_recorded_ = 0;
        let stack: *mut __Cr_optional_15d95<ThreadStackInfo> = ExecutionCoverage_test_thread_stack.p();
        if !__Cr_optional_15d95::<ThreadStackInfo>::__Cr_to_bool_const_7821f(stack) {
            __Cr_optional_15d95::<ThreadStackInfo>::__Cr_emplace_0_467_8af24(stack);
            // Read the current stack information. This will help us later detect if a
            // stack frame pointer is within bounds.
            rt::local!(attr, pthread_attr_t);
            let mut addr = std::ptr::null_mut::<rt::c_void>();
            let mut size: usize = 0;
            if pthread_getattr_np(pthread_self(), attr) == 0
                && pthread_attr_getstack(attr, &raw mut addr, &raw mut size) == 0
            {
                (*__Cr_optional_15d95::<ThreadStackInfo>::__Cr_op_arrow_35013(stack)).allocated_stack_region_start =
                    addr as *const i8;
                (*__Cr_optional_15d95::<ThreadStackInfo>::__Cr_op_arrow_35013(stack)).allocated_stack_region_size =
                    size;
                pthread_attr_destroy(attr);
            }
        }
        (*__Cr_optional_15d95::<ThreadStackInfo>::__Cr_op_arrow_35013(stack))
            .stack_frame_before_calling_property_function = Self::GetCurrentStackFrame();
    }

    #[inline]
    pub unsafe fn GetCurrentStackFrame() -> *mut i8 { rt::frame_address() as *mut i8 }

    /// The size of cmp coverage maps, it's a randomly picked value. But
    /// in the past we observe that it shouldn't be > 1MB otherwise it will
    /// be the bottleneck. Now it's 256KB.
    pub const kCmpCovMapSize: usize = 1024 * 256;

    #[inline]
    pub unsafe fn NewCoverageFound(this: *mut Self) -> bool { rt::atomic_load(&raw const (*this).new_coverage_, 0i32) }

    #[inline]
    pub unsafe fn SetNewCoverage(this: *mut Self, new_coverage: bool) {
        rt::atomic_store(&raw mut (*this).new_coverage_, new_coverage, 0i32);
    }

    #[inline]
    pub unsafe fn GetTablesOfRecentCompares(this: *mut Self) -> *mut TablesOfRecentCompares {
        &raw mut (*this).tables_of_recent_compares_
    }

    /// Right before target run, call this method with true; right after
    /// target run, call this method with false.
    #[inline]
    pub unsafe fn SetIsTracing(this: *mut Self, is_tracing: bool) {
        rt::atomic_store(&raw mut (*this).is_tracing_, is_tracing, 0i32);
    }

    #[inline]
    pub unsafe fn MaxStackUsed(this: *const Self) -> usize { (*this).max_stack_recorded_ as usize }

    #[inline]
    pub unsafe fn SetStackLimit(this: *mut Self, stack_limit: usize) { (*this).stack_limit_ = stack_limit; }

    #[inline]
    pub unsafe fn StackLimit(this: *const Self) -> usize { (*this).stack_limit_ }
}

/// New cmp coverage map.
/// `counter`: max counts of hits of a cmp instruction.
/// `hamming`: `sizeof(arg)` - hamming distance between the two args of a cmp
/// instruction.
/// `absolute`: 255 - `min(255, abs(arg1 - arg2))`. Absolute distance score.
/// If `counter_new` > `counter_old`, the score increases.
/// Else if `counter_new` == `counter_old`, then compare `hamming` and
/// `absolute`, any one of them has new value larger than old value, the score
/// increases.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionCoverage_CmpScore {
    pub counter: u8,
    pub hamming: u8,
    pub absolute: u8,
}

pub static ExecutionCoverage_test_thread_stack: rt::Global<__Cr_optional_15d95<ThreadStackInfo>> = rt::Global::zeroed();

impl ExecutionCoverage {
    /// Like on other coverage maps above, we record the max stack usage on
    /// different PC seen. This allows the runtime to mark "more stack usage" as
    /// "new coverage" per PC instead of globally.
    pub const kMaxStackMapSize: usize = 1024 * 256;
}

/// Represents the aggregate coverage of all inputs in the corpus. Used for
/// detecting if new coverage was triggered by executing an input.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CorpusCoverage {
    pub corpus_map_size_: usize,
    pub corpus_map_: *mut u8,
}

impl CorpusCoverage {
    /// Returns the number of unique edges covered by the corpus.
    #[inline]
    pub unsafe fn GetNumberOfCoveredEdges(this: *const Self) -> usize {
        let uncovered_edges =
            count_u8_ptr_i32((*this).corpus_map_, (*this).corpus_map_.add((*this).corpus_map_size_), &0) as usize;
        (*this).corpus_map_size_.wrapping_sub(uncovered_edges)
    }
}
