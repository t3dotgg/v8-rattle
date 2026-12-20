// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-code-coverage.h

use crate::include::v8_maybe::{Destroy, New};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::unique_array::{UniqueArray, unique_copy_of};
use crate::src::base::vector::{ConstVector, Vector, vector_of_2};
use crate::src::copies::lib::memory::make_unique_wasm_function_coverage_data;
use crate::src::wasm::decoder::NoValidationTag;
use crate::src::wasm::function_body_decoder_impl::{ControlBase, DecodingMode, WasmFullDecoder};
use crate::src::wasm::wasm_opcodes::WasmOpcode;

/// Represents a range of code byte offsets in the form [start, end], inclusive
/// at both ends.
/// Offsets are calculated from the start of the function wire bytes, not from
/// the start of the module.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeRange {
    pub start: i32,
    pub end: i32,
}

impl WasmCodeRange {
    #[inline]
    pub unsafe fn new() -> Self { Self { start: Self::NO_CODE_POSITION, end: Self::NO_CODE_POSITION } }

    #[inline]
    pub unsafe fn with_start(start: i32, end: i32) -> Self { Self { start, end } }

    pub const NO_CODE_POSITION: i32 = -1;
}

rt::forward!(WasmCodeRange as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFunctionCoverageData {
    pub code_ranges: UniqueArray<WasmCodeRange, *const WasmCodeRange>,
    pub counts: UniqueArray<u32>,
}

impl WasmFunctionCoverageData {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <UniqueArray<u32>>::destroy(&raw mut (*this).counts);
        UniqueArray::<WasmCodeRange, *const WasmCodeRange>::destroy(&raw mut (*this).code_ranges);
    }
}

rt::forward!(WasmFunctionCoverageData as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl WasmFunctionCoverageData {
    #[inline]
    pub unsafe fn construct(this: *mut Self, code_ranges: ConstVector<WasmCodeRange>) {
        (*this).code_ranges = UniqueArray::<WasmCodeRange, *const WasmCodeRange>::new();
        (*this).counts = <UniqueArray<u32>>::new();
        {
            rt::temp!(t, UniqueArray<u32>);
            <UniqueArray<u32>>::make(t.p(), code_ranges.size());
            <UniqueArray<u32>>::assign(&raw mut (*this).counts, t.live());
        }
        {
            rt::temp!(t, UniqueArray<WasmCodeRange>);
            unique_copy_of::<WasmCodeRange, ConstVector<WasmCodeRange>, ConstVector<WasmCodeRange>>(t.p(), code_ranges);
            UniqueArray::<WasmCodeRange, *const WasmCodeRange>::assign_2(&raw mut (*this).code_ranges, t.live());
        }
    }

    #[inline]
    pub unsafe fn code_ranges(this: *const Self) -> ConstVector<WasmCodeRange> {
        vector_of_2::<
            *const UniqueArray<WasmCodeRange, *const WasmCodeRange>,
            ConstVector<WasmCodeRange>,
            *const WasmCodeRange,
            UniqueArray<WasmCodeRange, *const WasmCodeRange>,
        >(&raw const (*this).code_ranges)
    }

    #[inline]
    pub unsafe fn counters(this: *const Self) -> Vector<u32> {
        vector_of_2::<*const UniqueArray<u32>, Vector<u32>, *mut u32, UniqueArray<u32>>(&raw const (*this).counts)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleCoverageData {
    /// There is a single WasmModuleCoverageData per NativeModule, that can be
    /// accessed concurrently from multiple Isolates.
    pub mutex: Mutex,
    pub function_data: UniqueArray<unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>>,
}

impl WasmModuleCoverageData {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <UniqueArray<unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>>>::destroy_2(
            &raw mut (*this).function_data,
        );
        Mutex::destroy(&raw mut (*this).mutex);
    }
}

rt::forward!(WasmModuleCoverageData as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl WasmModuleCoverageData {
    #[inline]
    pub unsafe fn construct(this: *mut Self, declared_function_count: u32) {
        Mutex::construct(&raw mut (*this).mutex);
        (*this).function_data =
            <UniqueArray<unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>>>::new();
        {
            rt::temp!(t, UniqueArray<unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>>);
            <UniqueArray<unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>>>::make_wasm_function_coverage_data(t.p(), declared_function_count as usize);
            <UniqueArray<unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>>>::assign_2(
                &raw mut (*this).function_data,
                t.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn install_coverage_data(
        this: *mut Self,
        declared_function_index: i32,
        code_ranges: ConstVector<WasmCodeRange>,
    ) -> *mut WasmFunctionCoverageData {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if !(*<UniqueArray<unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>>>::index_2(
            &raw const (*this).function_data,
            declared_function_index as usize,
        ))
        .to_bool()
        {
            {
                rt::temp!(t, unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>);
                *t.p() = make_unique_wasm_function_coverage_data(code_ranges);
                let a = t.live();
                unique_ptr::<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>::assign_move_unique_ptr(<UniqueArray<unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>>>::index_2(&raw const (*this).function_data, declared_function_index as usize), a);
            }
        }
        (*<UniqueArray<unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>>>::index_2(
            &raw const (*this).function_data,
            declared_function_index as usize,
        ))
        .get()
    }

    #[inline]
    pub unsafe fn function_count(this: *const Self) -> usize {
        <UniqueArray<unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>>>::size(
            &raw const (*this).function_data,
        )
    }

    #[inline]
    pub unsafe fn get_function_coverage_data(
        this: *const Self,
        function_index: usize,
    ) -> *mut WasmFunctionCoverageData {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex));
        (*<UniqueArray<unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>>>::index_2(
            &raw const (*this).function_data,
            function_index,
        ))
        .get()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCoverageInstrumentation<FullDecoder> {
    /// A precalculated set of code ranges that define the basic blocks in the
    /// current function. Note that the NativeModule can be deleted during the
    /// compilation, but these code ranges are kept alive via a shared_ptr in the
    /// CompilationEnv.
    pub coverage_code_ranges: ConstVector<WasmCodeRange>,
    /// Points to the current WasmCodeRange during compilation, it's used to decide
    /// whether we are in a new basic block and we need to emit coverage
    /// instrumentation.
    pub coverage_current_code_range: *const WasmCodeRange,
    /// Points to the start of an array of uint32_t counters that represent the
    /// coverage count for each basic block in the function. We emit
    /// instrumentation code to increase the counter with {emit_inc_i32_at}.
    pub coverage_count_array_addr: usize,
    pub _of: std::marker::PhantomData<FullDecoder>,
}

impl<T: Copy, U: Copy, V: Copy>
    WasmCoverageInstrumentation<WasmFullDecoder<NoValidationTag, T, { DecodingMode::FunctionBody as u32 }, U, V>>
{
    #[inline]
    pub unsafe fn new(coverage_data: *mut WasmFunctionCoverageData) -> Self {
        let mut this = Self {
            coverage_code_ranges: ConstVector::<WasmCodeRange>::new(),
            coverage_current_code_range: std::ptr::null::<WasmCodeRange>(),
            coverage_count_array_addr: 0,
            _of: std::marker::PhantomData,
        };
        this.coverage_code_ranges = WasmFunctionCoverageData::code_ranges(coverage_data);
        this.coverage_current_code_range = this.coverage_code_ranges.begin();
        this.coverage_count_array_addr = WasmFunctionCoverageData::counters(coverage_data).data() as usize;
        this
    }

    #[inline]
    pub unsafe fn emit_coverage_instrumentation_if_reachable(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<NoValidationTag, T, { DecodingMode::FunctionBody as u32 }, U, V>,
        opcode: WasmOpcode,
        emit_coverage_inc: impl Fn(usize) + Copy,
    ) {
        if !ControlBase::<U>::reachable(
            WasmFullDecoder::<NoValidationTag, T, { DecodingMode::FunctionBody as u32 }, U, V>::control_at(decoder, 0)
                as *const ControlBase<U>,
        ) {
            return;
        }
        if (*this).coverage_current_code_range == (*this).coverage_code_ranges.end() {
            return;
        }
        while (*(*this).coverage_current_code_range).end
            < WasmFullDecoder::<NoValidationTag, T, { DecodingMode::FunctionBody as u32 }, U, V>::position(decoder)
        {
            (*this).coverage_current_code_range = (*this).coverage_current_code_range.add(1);
        }
        if (*(*this).coverage_current_code_range).start
            <= WasmFullDecoder::<NoValidationTag, T, { DecodingMode::FunctionBody as u32 }, U, V>::position(decoder)
        {
            // Emit code coverage instrumentation.
            let counter_addr = (*this).coverage_count_array_addr.wrapping_add(
                (rt::ptr_diff((*this).coverage_current_code_range, (*this).coverage_code_ranges.begin()) as usize)
                    .wrapping_mul(size_of::<u32>()),
            );
            emit_coverage_inc(counter_addr);
            (*this).coverage_current_code_range = (*this).coverage_current_code_range.add(1);
        }
    }
}
