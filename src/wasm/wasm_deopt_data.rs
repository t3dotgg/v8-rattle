// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-deopt-data.cc, src/wasm/wasm-deopt-data.h

use crate::include::v8_maybe::New;
use crate::lib::deque::eq;
use crate::lib::memory::allocator;
use crate::lib::numeric::accumulate_deoptimization_literal;
use crate::lib::vector::vector;
use crate::src::base::logging::{check_eq, check_ge, check_lt, v8_fatal};
use crate::src::base::memory::read_unaligned_value_2;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::Vector;
use crate::src::codegen::x64::register_x64::Register;
use crate::src::objects::deoptimization_data::{DeoptimizationLiteral, DeoptimizationLiteralKind};
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::zone::zone_containers::ZoneDeque;
use rt::{Place as _, Ptr, Text as _};

/// The "header" of the full deopt data for an optimized wasm function containing
/// overall counts used to access the underlying translated values, literals etc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDeoptData {
    /// Count of deopt points.
    pub entry_count: u32,
    pub translation_array_size: u32,
    pub num_deopt_literals: u32,
    /// The offset inside the code to the first deopt builtin call instruction.
    /// This is used to map a pc back to a the "deopt index".
    pub deopt_exit_start_offset: i32,
    /// The count of eager deopt points.
    pub eager_deopt_count: i32,
}

impl WasmDeoptData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            entry_count: 0,
            translation_array_size: 0,
            num_deopt_literals: 0,
            deopt_exit_start_offset: 0,
            eager_deopt_count: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDeoptEntry {
    /// The wire bytes offset of the deopt point. This is used to map a deopt entry
    /// to a liftoff deopt point.
    pub bytecode_offset: BytecodeOffset,
    /// The index inside the translations array at which this deopt entry starts.
    /// (The translations array is shared for all deopt points of a function.)
    pub translation_index: i32,
}

impl WasmDeoptEntry {
    #[inline]
    pub unsafe fn new() -> Self { Self { bytecode_offset: BytecodeOffset::none(), translation_index: -1 } }
}

rt::forward!(WasmDeoptEntry as New: new() -> Self = Self::new);

/// A view to access the deopt data stored in the WasmCode's metadata as raw
/// bytes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDeoptView {
    pub deopt_data: Vector<u8>,
    pub base_data: WasmDeoptData,
}

impl WasmDeoptView {
    #[inline]
    pub unsafe fn new(deopt_data: Vector<u8>) -> Self {
        let mut this = Self { deopt_data, base_data: WasmDeoptData::new() };
        if !deopt_data.empty() {
            // DCHECK_GE(deopt_data.size(), sizeof(WasmDeoptData));
            rt::memcpy_inline(
                this.base_data.p().cast::<rt::c_void>(),
                this.deopt_data.begin().cast::<rt::c_void>(),
                size_of::<WasmDeoptData>(),
            );
        }
        this
    }

    #[inline]
    // DCHECK(HasDeoptData());
    pub unsafe fn get_deopt_data(&self) -> Ptr<WasmDeoptData> { self.base_data.p() }

    #[inline]
    // DCHECK(HasDeoptData());
    pub unsafe fn get_translations_array(&self) -> Vector<u8> {
        Vector::with_data(
            self.deopt_data.begin().add(size_of::<WasmDeoptData>()),
            self.base_data.translation_array_size as usize,
        )
    }

    #[inline]
    pub unsafe fn get_deopt_entry(&self, deopt_index: u32) -> WasmDeoptEntry {
        // DCHECK(HasDeoptData());
        check_lt!(deopt_index, self.base_data.entry_count, c"deopt_index < base_data_.entry_count");
        let begin = self
            .deopt_data
            .begin()
            .add(size_of::<WasmDeoptData>())
            .offset(self.base_data.translation_array_size as isize);
        read_unaligned_value_2(begin.add(size_of::<WasmDeoptEntry>() * deopt_index as usize).raw() as usize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDeoptDataProcessor {
    pub _empty: u8,
}

/// All the information needed by the deoptimizer to know what the Liftoff frame
/// has to look like.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffFrameDescriptionForDeopt {
    pub wire_bytes_offset: u32,
    pub pc_offset: u32,
    pub var_state: vector<LiftoffVarState, allocator<LiftoffVarState>>,
    /// If the trusted_instance is cached in a register additionally to the stack
    /// slot, this register needs to be updated as well.
    pub trusted_instance: Register,
    pub total_frame_size: i32,
}

impl LiftoffFrameDescriptionForDeopt {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            wire_bytes_offset: other.wire_bytes_offset,
            pc_offset: other.pc_offset,
            var_state: vector::new_move(other.var_state.p()),
            trusted_instance: other.trusted_instance,
            total_frame_size: other.total_frame_size,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.var_state.destroy(); }
}

impl rt::Destroy for LiftoffFrameDescriptionForDeopt {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiftoffFrameDescriptionForDeopt) { LiftoffFrameDescriptionForDeopt::destroy(&*this) }
}

impl WasmDeoptView {
    pub unsafe fn build_deoptimization_literal_array(
        &self,
        ret: Ptr<vector<DeoptimizationLiteral, allocator<DeoptimizationLiteral>>>,
    ) {
        // DCHECK(HasDeoptData());
        *ret.m() = vector::<DeoptimizationLiteral, allocator<DeoptimizationLiteral>>::with_n(
            self.base_data.num_deopt_literals as usize,
        );
        let _deopt_literals = rt::guard(ret);
        let buffer = self
            .deopt_data
            .add(size_of::<WasmDeoptData>())
            .add(self.base_data.translation_array_size as usize)
            .add(size_of::<WasmDeoptEntry>() * self.base_data.entry_count as usize);
        let mut i: u32 = 0;
        while i < self.base_data.num_deopt_literals {
            buffer.add_assign(DeoptimizationLiteral::read(buffer, ret.data_mut().offset(i as isize)));
            i += 1;
        }
        // DCHECK_EQ(0, buffer.size());
        core::mem::forget(_deopt_literals);
    }
}

impl WasmDeoptDataProcessor {
    pub unsafe fn serialize(
        ret: Ptr<UniqueArray<u8>>,
        deopt_exit_start_offset: i32,
        eager_deopt_count: i32,
        translation_array: Vector<u8>,
        deopt_entries: Vector<WasmDeoptEntry>,
        deopt_literals: Ptr<ZoneDeque<DeoptimizationLiteral>>,
    ) {
        check_ge!(eager_deopt_count, 0, c"eager_deopt_count >= 0");
        check_eq!(
            deopt_entries.size(),
            eager_deopt_count as usize,
            c"deopt_entries.size() == static_cast<size_t>(eager_deopt_count)"
        );
        let mut data = WasmDeoptData::new();
        data.entry_count = eager_deopt_count as u32;
        data.deopt_exit_start_offset = deopt_exit_start_offset;
        data.eager_deopt_count = eager_deopt_count;
        data.num_deopt_literals = deopt_literals.size() as u32;
        data.translation_array_size = translation_array.size() as u32;
        let translation_array_byte_size = translation_array.size().wrapping_mul(size_of::<u8>());
        let deopt_entries_byte_size = deopt_entries.size().wrapping_mul(size_of::<WasmDeoptEntry>());
        let deopt_literals_byte_size = accumulate_deoptimization_literal(
            deopt_literals.begin(),
            deopt_literals.end(),
            0,
            |acc: usize, literal: Ptr<DeoptimizationLiteral>| acc.wrapping_add(literal.serialization_size()),
        );
        let byte_size: usize = size_of::<WasmDeoptData>()
            .wrapping_add(translation_array_byte_size)
            .wrapping_add(deopt_entries_byte_size)
            .wrapping_add(deopt_literals_byte_size);
        UniqueArray::make(ret, byte_size);
        let _result = rt::guard(ret);
        let remaining_buffer = Vector::from_span(ret.as_span());
        rt::memcpy_inline(
            remaining_buffer.begin().cast::<rt::c_void>(),
            data.p().cast::<rt::c_void>(),
            size_of::<WasmDeoptData>(),
        );
        remaining_buffer.add_assign(size_of::<WasmDeoptData>());
        rt::memcpy(
            remaining_buffer.begin().cast::<rt::c_void>(),
            translation_array.data().cast::<rt::c_void>(),
            translation_array_byte_size,
        );
        remaining_buffer.add_assign(translation_array_byte_size);
        rt::memcpy(
            remaining_buffer.begin().cast::<rt::c_void>(),
            deopt_entries.data().cast::<rt::c_void>(),
            deopt_entries_byte_size,
        );
        remaining_buffer.add_assign(deopt_entries_byte_size);
        let begin = deopt_literals.begin();
        let end = deopt_literals.end();
        while !eq(begin, end) {
            let literal = begin.deref();
            // We can't serialize objects. Wasm should never contain object literals as
            // it is isolate-independent.
            let _cmp = !matches!(literal.kind(), DeoptimizationLiteralKind::Object);
            rt::check!(_cmp, v8_fatal, c"literal.kind() != DeoptimizationLiteralKind::kObject");
            remaining_buffer.add_assign(literal.write(remaining_buffer));
            begin.inc::<32>();
        }
        // DCHECK_EQ(0, remaining_buffer.size());
        core::mem::forget(_result);
    }
}
