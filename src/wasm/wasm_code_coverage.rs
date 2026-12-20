// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-code-coverage.h

use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::unique_array::{
    UniqueArray_WasmCodeRange, UniqueArray_c6d4, UniqueArray_const_WasmCodeRange, UniqueArray_u32,
    UniqueCopyOf_Vector_const_WasmCodeRange,
};
use crate::src::base::vector::{VectorOf_4b45, VectorOf_UniqueArray_u32_ref, Vector_const_WasmCodeRange, Vector_u32};
use crate::src::copies::lib::__memory::unique_ptr::{make_unique_2ef0, unique_ptr_WasmFunctionCoverageData};
use crate::src::wasm::baseline::liftoff_compiler::LiftoffCompiler_EmitCoverageInstrumentationIfReachable_Lambda;
use crate::src::wasm::function_body_decoder_impl::{
    ControlBase_2dd8, WasmFullDecoder_NoValidationTag_LiftoffCompiler, WasmFullDecoder_NoValidationTag_cbac,
    wasm_ControlBase_Value_NoValidationTag_9f549,
};
use crate::src::wasm::turboshaft_graph_interface::TurboshaftGraphBuildingInterface_EmitCoverageInstrumentationIfReachable_Lambda;
use crate::src::wasm::wasm_opcodes::WasmOpcode;

// Represents a range of code byte offsets in the form [start, end], inclusive
// at both ends.
// Offsets are calculated from the start of the function wire bytes, not from
// the start of the module.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeRange {
    pub start: i32,
    pub end: i32,
}

impl WasmCodeRange {
    #[inline]
    pub unsafe fn new() -> Self { Self { start: Self::kNoCodePosition, end: Self::kNoCodePosition } }

    #[inline]
    pub unsafe fn new_i32(start: i32, end: i32) -> Self { Self { start, end } }

    pub const kNoCodePosition: i32 = -1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFunctionCoverageData {
    pub code_ranges_: UniqueArray_const_WasmCodeRange,
    pub counts_: UniqueArray_u32,
}

impl WasmFunctionCoverageData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        UniqueArray_u32::dtor(&raw mut (*this).counts_);
        UniqueArray_const_WasmCodeRange::dtor(&raw mut (*this).code_ranges_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, code_ranges: Vector_const_WasmCodeRange) {
        (*this).code_ranges_ = UniqueArray_const_WasmCodeRange::new();
        (*this).counts_ = UniqueArray_u32::new();
        {
            rt::temp!(t_1, UniqueArray_u32);
            UniqueArray_u32::New(t_1.p(), code_ranges.size());
            UniqueArray_u32::op_assign_u32(&raw mut (*this).counts_, t_1.live())
        };
        {
            rt::temp!(t_2, UniqueArray_WasmCodeRange);
            UniqueCopyOf_Vector_const_WasmCodeRange(t_2.p(), code_ranges);
            UniqueArray_const_WasmCodeRange::op_assign_WasmCodeRange(&raw mut (*this).code_ranges_, t_2.live())
        };
    }

    #[inline]
    pub unsafe fn code_ranges(this: *const Self) -> Vector_const_WasmCodeRange {
        VectorOf_4b45(&raw const (*this).code_ranges_)
    }

    #[inline]
    pub unsafe fn counters(this: *const Self) -> Vector_u32 { VectorOf_UniqueArray_u32_ref(&raw const (*this).counts_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleCoverageData {
    // There is a single WasmModuleCoverageData per NativeModule, that can be
    // accessed concurrently from multiple Isolates.
    pub mutex_: Mutex,
    pub function_data_: UniqueArray_c6d4,
}

impl WasmModuleCoverageData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        UniqueArray_c6d4::dtor(&raw mut (*this).function_data_);
        Mutex::dtor(&raw mut (*this).mutex_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, declared_function_count: u32) {
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).function_data_ = UniqueArray_c6d4::new();
        {
            rt::temp!(t_1, UniqueArray_c6d4);
            UniqueArray_c6d4::New(t_1.p(), declared_function_count as usize);
            UniqueArray_c6d4::op_assign_d6c3(&raw mut (*this).function_data_, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn InstallCoverageData(
        this: *mut Self,
        declared_function_index: i32,
        code_ranges: Vector_const_WasmCodeRange,
    ) -> *mut WasmFunctionCoverageData {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        if !(*UniqueArray_c6d4::op_index(&raw const (*this).function_data_, declared_function_index as usize)).to_bool()
        {
            {
                rt::temp!(t_2, unique_ptr_WasmFunctionCoverageData);
                *t_2.p() = make_unique_2ef0(code_ranges);
                let a_1 = t_2.live();
                unique_ptr_WasmFunctionCoverageData::op_assign(
                    UniqueArray_c6d4::op_index(&raw const (*this).function_data_, declared_function_index as usize),
                    a_1,
                )
            };
        }
        (*UniqueArray_c6d4::op_index(&raw const (*this).function_data_, declared_function_index as usize)).get()
    }

    #[inline]
    pub unsafe fn function_count(this: *const Self) -> usize {
        UniqueArray_c6d4::size(&raw const (*this).function_data_)
    }

    #[inline]
    pub unsafe fn GetFunctionCoverageData(this: *const Self, function_index: usize) -> *mut WasmFunctionCoverageData {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex_));
        (*UniqueArray_c6d4::op_index(&raw const (*this).function_data_, function_index)).get()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCoverageInstrumentation_ff65 {
    // A precalculated set of code ranges that define the basic blocks in the
    // current function. Note that the NativeModule can be deleted during the
    // compilation, but these code ranges are kept alive via a shared_ptr in the
    // CompilationEnv.
    pub coverage_code_ranges_: Vector_const_WasmCodeRange,
    // Points to the current WasmCodeRange during compilation, it's used to decide
    // whether we are in a new basic block and we need to emit coverage
    // instrumentation.
    pub coverage_current_code_range_: *const WasmCodeRange,
    // Points to the start of an array of uint32_t counters that represent the
    // coverage count for each basic block in the function. We emit
    // instrumentation code to increase the counter with {emit_inc_i32_at}.
    pub coverage_count_array_addr_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCoverageInstrumentation_4451 {
    // A precalculated set of code ranges that define the basic blocks in the
    // current function. Note that the NativeModule can be deleted during the
    // compilation, but these code ranges are kept alive via a shared_ptr in the
    // CompilationEnv.
    pub coverage_code_ranges_: Vector_const_WasmCodeRange,
    // Points to the current WasmCodeRange during compilation, it's used to decide
    // whether we are in a new basic block and we need to emit coverage
    // instrumentation.
    pub coverage_current_code_range_: *const WasmCodeRange,
    // Points to the start of an array of uint32_t counters that represent the
    // coverage count for each basic block in the function. We emit
    // instrumentation code to increase the counter with {emit_inc_i32_at}.
    pub coverage_count_array_addr_: usize,
}

impl WasmCoverageInstrumentation_ff65 {
    #[inline]
    pub unsafe fn new(coverage_data: *mut WasmFunctionCoverageData) -> Self {
        let mut this = Self {
            coverage_code_ranges_: Vector_const_WasmCodeRange::new(),
            coverage_current_code_range_: std::ptr::null::<WasmCodeRange>(),
            coverage_count_array_addr_: 0,
        };
        this.coverage_code_ranges_ = WasmFunctionCoverageData::code_ranges(coverage_data);
        this.coverage_current_code_range_ = this.coverage_code_ranges_.begin();
        this.coverage_count_array_addr_ = WasmFunctionCoverageData::counters(coverage_data).data() as usize;
        this
    }
}

impl WasmCoverageInstrumentation_4451 {
    #[inline]
    pub unsafe fn new(coverage_data: *mut WasmFunctionCoverageData) -> Self {
        let mut this = Self {
            coverage_code_ranges_: Vector_const_WasmCodeRange::new(),
            coverage_current_code_range_: std::ptr::null::<WasmCodeRange>(),
            coverage_count_array_addr_: 0,
        };
        this.coverage_code_ranges_ = WasmFunctionCoverageData::code_ranges(coverage_data);
        this.coverage_current_code_range_ = this.coverage_code_ranges_.begin();
        this.coverage_count_array_addr_ = WasmFunctionCoverageData::counters(coverage_data).data() as usize;
        this
    }
}

impl WasmCoverageInstrumentation_ff65 {
    #[inline]
    pub unsafe fn EmitCoverageInstrumentationIfReachable_Lambda(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_LiftoffCompiler,
        opcode: WasmOpcode,
        emit_coverage_inc: LiftoffCompiler_EmitCoverageInstrumentationIfReachable_Lambda,
    ) {
        if !ControlBase_2dd8::reachable(
            WasmFullDecoder_NoValidationTag_LiftoffCompiler::control_at(decoder, 0) as *const ControlBase_2dd8
        ) {
            return;
        }
        if (*this).coverage_current_code_range_ == (*this).coverage_code_ranges_.end() {
            return;
        }
        while (*(*this).coverage_current_code_range_).end
            < WasmFullDecoder_NoValidationTag_LiftoffCompiler::position(decoder)
        {
            (*this).coverage_current_code_range_ = (*this).coverage_current_code_range_.add(1);
        }
        if (*(*this).coverage_current_code_range_).start
            <= WasmFullDecoder_NoValidationTag_LiftoffCompiler::position(decoder)
        {
            // Emit code coverage instrumentation.
            let counter_addr: usize = (*this).coverage_count_array_addr_.wrapping_add(
                (rt::ptr_diff((*this).coverage_current_code_range_, (*this).coverage_code_ranges_.begin()) as usize)
                    .wrapping_mul(size_of::<u32>()),
            );
            LiftoffCompiler_EmitCoverageInstrumentationIfReachable_Lambda::call(
                &raw const emit_coverage_inc,
                counter_addr,
            );
            (*this).coverage_current_code_range_ = (*this).coverage_current_code_range_.add(1);
        }
    }
}

impl WasmCoverageInstrumentation_4451 {
    #[inline]
    pub unsafe fn EmitCoverageInstrumentationIfReachable_Lambda(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_NoValidationTag_cbac,
        opcode: WasmOpcode,
        emit_coverage_inc: TurboshaftGraphBuildingInterface_EmitCoverageInstrumentationIfReachable_Lambda,
    ) {
        if !wasm_ControlBase_Value_NoValidationTag_9f549::reachable(WasmFullDecoder_NoValidationTag_cbac::control_at(
            decoder, 0,
        )
            as *const wasm_ControlBase_Value_NoValidationTag_9f549)
        {
            return;
        }
        if (*this).coverage_current_code_range_ == (*this).coverage_code_ranges_.end() {
            return;
        }
        while (*(*this).coverage_current_code_range_).end < WasmFullDecoder_NoValidationTag_cbac::position(decoder) {
            (*this).coverage_current_code_range_ = (*this).coverage_current_code_range_.add(1);
        }
        if (*(*this).coverage_current_code_range_).start <= WasmFullDecoder_NoValidationTag_cbac::position(decoder) {
            // Emit code coverage instrumentation.
            let counter_addr: usize = (*this).coverage_count_array_addr_.wrapping_add(
                (rt::ptr_diff((*this).coverage_current_code_range_, (*this).coverage_code_ranges_.begin()) as usize)
                    .wrapping_mul(size_of::<u32>()),
            );
            TurboshaftGraphBuildingInterface_EmitCoverageInstrumentationIfReachable_Lambda::call(
                &raw const emit_coverage_inc,
                counter_addr,
            );
            (*this).coverage_current_code_range_ = (*this).coverage_current_code_range_.add(1);
        }
    }
}
