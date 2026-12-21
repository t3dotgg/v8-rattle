// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-code-coverage.h

use std::marker::PhantomData;
use crate::include::v8_maybe::New;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_wasm_code_range};
use crate::src::base::vector::{Vector, vector_of};
use crate::src::copies::lib::memory::make_unique_wasm_function_coverage_data;
use crate::src::wasm::decoder::NoValidationTag;
use crate::src::wasm::function_body_decoder_impl::{ControlBase, DecodingMode, WasmFullDecoder};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use rt::{Place as _, Ptr, Text as _};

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
    pub code_ranges: UniqueArray<WasmCodeRange>,
    pub counts: UniqueArray<u32>,
}

impl WasmFunctionCoverageData {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.counts.destroy();
        self.code_ranges.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, code_ranges: Vector<WasmCodeRange>) {
        self.m().code_ranges = UniqueArray::<WasmCodeRange>::new();
        self.m().counts = UniqueArray::<u32>::new();
        {
            rt::object!(t = UniqueArray::<u32>::make(code_ranges.size()));
            self.counts.assign(t);
        }
        rt::object!(UniqueArray<WasmCodeRange>, t = unique_copy_of_wasm_code_range(code_ranges));
        self.code_ranges.assign_2(t);
    }

    #[inline]
    pub unsafe fn code_ranges(&self) -> Vector<WasmCodeRange> { vector_of(self.code_ranges.p()) }

    #[inline]
    pub unsafe fn counters(&self) -> Vector<u32> { vector_of(self.counts.p()) }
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
    pub unsafe fn destroy(&self) {
        self.function_data.destroy();
        self.mutex.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, declared_function_count: u32) {
        self.mutex.construct();
        self.m().function_data =
            UniqueArray::<unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>>::new();
        rt::object!(t = UniqueArray::<unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>>::make_wasm_function_coverage_data(declared_function_count as usize));
        self.function_data.assign(t);
    }

    #[inline]
    pub unsafe fn install_coverage_data(
        &self,
        declared_function_index: i32,
        code_ranges: Vector<WasmCodeRange>,
    ) -> Ptr<WasmFunctionCoverageData> {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if !self.function_data.index_2(declared_function_index as usize).to_bool() {
            rt::scoped!(unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>, t = make_unique_wasm_function_coverage_data(code_ranges));
            self.function_data.index_2(declared_function_index as usize).assign_move::<(), (), ()>(t.p());
            // DCHECK_EQ(function_data[declared_function_index]->code_ranges(), code_ranges);
        }
        self.function_data.index_2(declared_function_index as usize).get()
    }

    #[inline]
    pub unsafe fn function_count(&self) -> usize { self.function_data.size() }

    #[inline]
    pub unsafe fn get_function_coverage_data(&self, function_index: usize) -> Ptr<WasmFunctionCoverageData> {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        // DCHECK_LT(function_index, function_data.size());
        self.function_data.index_2(function_index).get()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCoverageInstrumentation<FullDecoder> {
    /// A precalculated set of code ranges that define the basic blocks in the
    /// current function. Note that the NativeModule can be deleted during the
    /// compilation, but these code ranges are kept alive via a shared_ptr in the
    /// CompilationEnv.
    pub coverage_code_ranges: Vector<WasmCodeRange>,
    /// Points to the current WasmCodeRange during compilation, it's used to decide
    /// whether we are in a new basic block and we need to emit coverage
    /// instrumentation.
    pub coverage_current_code_range: Ptr<WasmCodeRange>,
    /// Points to the start of an array of uint32_t counters that represent the
    /// coverage count for each basic block in the function. We emit
    /// instrumentation code to increase the counter with {emit_inc_i32_at}.
    pub coverage_count_array_addr: usize,
    pub _of: PhantomData<FullDecoder>,
}

impl<T: Copy, U: Copy, V: Copy>
    WasmCoverageInstrumentation<WasmFullDecoder<NoValidationTag, T, { DecodingMode::FunctionBody as u32 }, U, V>>
{
    #[inline]
    pub unsafe fn new(coverage_data: Ptr<WasmFunctionCoverageData>) -> Self {
        let mut this = Self {
            coverage_code_ranges: Vector::new(),
            coverage_current_code_range: Ptr::null(),
            coverage_count_array_addr: 0,
            _of: PhantomData,
        };
        // DCHECK(v8_flags.wasm_code_coverage);
        // DCHECK_NOT_NULL(coverage_data);
        this.coverage_code_ranges = coverage_data.code_ranges();
        this.coverage_current_code_range = this.coverage_code_ranges.begin();
        this.coverage_count_array_addr = coverage_data.counters().data().raw() as usize;
        this
    }

    #[inline]
    pub unsafe fn emit_coverage_instrumentation_if_reachable(
        &self,
        decoder: Ptr<WasmFullDecoder<NoValidationTag, T, { DecodingMode::FunctionBody as u32 }, U, V>>,
        opcode: WasmOpcode,
        emit_coverage_inc: impl Fn(usize) + Copy,
    ) {
        if !decoder.control_at(0).cast::<ControlBase<U>>().reachable() {
            return;
        }
        if self.coverage_current_code_range == self.coverage_code_ranges.end() {
            return;
        }
        while self.coverage_current_code_range.end < decoder.position() {
            self.m().coverage_current_code_range = self.coverage_current_code_range.add(1);
        }
        if self.coverage_current_code_range.start <= decoder.position() {
            // Emit code coverage instrumentation.
            let counter_addr = self.coverage_count_array_addr.wrapping_add(
                (rt::ptr_diff(self.coverage_current_code_range, self.coverage_code_ranges.begin()) as usize)
                    .wrapping_mul(size_of::<u32>()),
            );
            emit_coverage_inc(counter_addr);
            self.m().coverage_current_code_range = self.coverage_current_code_range.add(1);
        }
    }
}
