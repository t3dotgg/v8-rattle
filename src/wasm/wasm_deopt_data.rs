// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-deopt-data.cc, src/wasm/wasm-deopt-data.h

use crate::lib::__numeric::accumulate::accumulate_ec20;
use crate::lib::__vector::vector::{vector_DeoptimizationLiteral, vector_LiftoffVarState};
use crate::lib::deque::{__Cr_deque_ed089, __Cr_op_eq_T_T_74c59, __deque_iterator_f71c};
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal, base_CmpNEImpl_T_T_425_e82cf};
use crate::src::base::memory::ReadUnalignedValue_WasmDeoptEntry;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::codegen::x64::register_x64::Register;
use crate::src::copies::base::logging::{CmpGEImpl_i32_i32, CmpLTImpl_u32_u32};
use crate::src::objects::deoptimization_data::{DeoptimizationLiteral, deoptimization_literal_kind};
use crate::src::utils::utils::BytecodeOffset;
use crate::src::zone::zone_containers::ZoneDeque;

impl WasmDeoptView {
    pub unsafe fn BuildDeoptimizationLiteralArray(ret: *mut vector_DeoptimizationLiteral, this: *mut Self) {
        vector_DeoptimizationLiteral::__Cr_ctor_usize_48b41(ret, (*this).base_data_.num_deopt_literals as usize);
        let _deopt_literals = rt::guard(ret);
        let mut buffer = (*this)
            .deopt_data_
            .op_add(size_of::<WasmDeoptData>())
            .op_add((*this).base_data_.translation_array_size as usize)
            .op_add(size_of::<WasmDeoptEntry>().wrapping_mul((*this).base_data_.entry_count as usize));
        let mut i: u32 = 0;
        while i < (*this).base_data_.num_deopt_literals {
            base_Vector_d161b::<u8>::op_add_assign(
                &raw mut buffer,
                DeoptimizationLiteral::Read(buffer, vector_DeoptimizationLiteral::data(ret).offset(i as isize)),
            );
            i = i.wrapping_add(1);
        }
        core::mem::forget(_deopt_literals);
    }
}

impl WasmDeoptDataProcessor {
    pub unsafe fn Serialize(
        ret: *mut UniqueArray<u8, *mut u8>,
        deopt_exit_start_offset: i32,
        eager_deopt_count: i32,
        translation_array: base_Vector_d161b<u8>,
        deopt_entries: base_Vector_02473<WasmDeoptEntry>,
        deopt_literals: *const ZoneDeque<DeoptimizationLiteral>,
    ) {
        let _cmp = CmpGEImpl_i32_i32(eager_deopt_count, 0);
        rt::check!(_cmp, V8_Fatal, c"eager_deopt_count >= 0");
        let _cmp = CmpEQImpl_usize_usize(deopt_entries.size(), eager_deopt_count as usize);
        rt::check!(_cmp, V8_Fatal, c"deopt_entries.size() == static_cast<size_t>(eager_deopt_count)");
        let mut data = WasmDeoptData::new();
        data.entry_count = eager_deopt_count as u32;
        data.deopt_exit_start_offset = deopt_exit_start_offset;
        data.eager_deopt_count = eager_deopt_count;
        data.num_deopt_literals = __Cr_deque_ed089::<DeoptimizationLiteral>::size(
            deopt_literals as *const __Cr_deque_ed089<DeoptimizationLiteral>,
        ) as u32;
        data.translation_array_size = translation_array.size() as u32;
        let translation_array_byte_size = translation_array.size().wrapping_mul(size_of::<u8>());
        let deopt_entries_byte_size = deopt_entries.size().wrapping_mul(size_of::<WasmDeoptEntry>());
        let deopt_literals_byte_size = accumulate_ec20(
            __Cr_deque_ed089::<DeoptimizationLiteral>::begin_const(
                deopt_literals as *const __Cr_deque_ed089<DeoptimizationLiteral>,
            ),
            __Cr_deque_ed089::<DeoptimizationLiteral>::end_const(
                deopt_literals as *const __Cr_deque_ed089<DeoptimizationLiteral>,
            ),
            0,
            WasmDeoptDataProcessor_Serialize_Lambda { _empty: 0 },
        );
        let byte_size: usize = size_of::<WasmDeoptData>()
            .wrapping_add(translation_array_byte_size)
            .wrapping_add(deopt_entries_byte_size)
            .wrapping_add(deopt_literals_byte_size);
        UniqueArray::<u8, *mut u8>::base_New_usize_ecb4d(ret, byte_size);
        let _result = rt::guard(ret);
        let mut remaining_buffer =
            base_Vector_02473::<u8>::new_T_59(UniqueArray::<u8, *mut u8>::base_as_span_const_05b4d(ret));
        rt::memcpy_inline(
            remaining_buffer.begin() as *mut rt::c_void,
            &raw mut data as *const rt::c_void,
            size_of::<WasmDeoptData>(),
        );
        base_Vector_02473::<u8>::op_add_assign(&raw mut remaining_buffer, size_of::<WasmDeoptData>());
        rt::memcpy(
            remaining_buffer.begin() as *mut rt::c_void,
            translation_array.data() as *const rt::c_void,
            translation_array_byte_size,
        );
        base_Vector_02473::<u8>::op_add_assign(&raw mut remaining_buffer, translation_array_byte_size);
        rt::memcpy(
            remaining_buffer.begin() as *mut rt::c_void,
            deopt_entries.data() as *const rt::c_void,
            deopt_entries_byte_size,
        );
        base_Vector_02473::<u8>::op_add_assign(&raw mut remaining_buffer, deopt_entries_byte_size);
        let mut begin_1 = __Cr_deque_ed089::<DeoptimizationLiteral>::begin_const(
            deopt_literals as *const __Cr_deque_ed089<DeoptimizationLiteral>,
        );
        let end_1 = __Cr_deque_ed089::<DeoptimizationLiteral>::end_const(
            deopt_literals as *const __Cr_deque_ed089<DeoptimizationLiteral>,
        );
        while !__Cr_op_eq_T_T_74c59::<DeoptimizationLiteral>(begin_1, end_1) {
            let literal = begin_1.op_deref();
            // We can't serialize objects. Wasm should never contain object literals as
            // it is isolate-independent.
            let _cmp = base_CmpNEImpl_T_T_425_e82cf((*literal).kind(), deoptimization_literal_kind::kObject);
            rt::check!(_cmp, V8_Fatal, c"literal.kind() != DeoptimizationLiteralKind::kObject");
            base_Vector_02473::<u8>::op_add_assign(
                &raw mut remaining_buffer,
                DeoptimizationLiteral::Write(literal, remaining_buffer),
            );
            __deque_iterator_f71c::__Cr_op_inc_7c36d::<32>(&raw mut begin_1);
        }
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDeoptDataProcessor_Serialize_Lambda {
    pub _empty: u8,
}

impl WasmDeoptDataProcessor_Serialize_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, acc: usize, literal: *const DeoptimizationLiteral) -> usize {
        acc.wrapping_add(DeoptimizationLiteral::SerializationSize(literal))
    }
}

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
    pub unsafe fn new() -> Self { Self { bytecode_offset: BytecodeOffset::None_(), translation_index: -1 } }
}

/// A view to access the deopt data stored in the WasmCode's metadata as raw
/// bytes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDeoptView {
    pub deopt_data_: base_Vector_d161b<u8>,
    pub base_data_: WasmDeoptData,
}

impl WasmDeoptView {
    #[inline]
    pub unsafe fn new(deopt_data: base_Vector_d161b<u8>) -> Self {
        let mut this = Self { deopt_data_: deopt_data, base_data_: WasmDeoptData::new() };
        if !deopt_data.empty() {
            rt::memcpy_inline(
                &raw mut this.base_data_ as *mut rt::c_void,
                this.deopt_data_.begin() as *const rt::c_void,
                size_of::<WasmDeoptData>(),
            );
        }
        this
    }

    #[inline]
    pub unsafe fn GetDeoptData(this: *const Self) -> *const WasmDeoptData { &raw const (*this).base_data_ }

    #[inline]
    pub unsafe fn GetTranslationsArray(this: *const Self) -> base_Vector_d161b<u8> {
        base_Vector_d161b::<u8>::new_T_usize(
            (*this).deopt_data_.begin().add(size_of::<WasmDeoptData>()),
            (*this).base_data_.translation_array_size as usize,
        )
    }

    #[inline]
    pub unsafe fn GetDeoptEntry(this: *const Self, deopt_index: u32) -> WasmDeoptEntry {
        let _cmp = CmpLTImpl_u32_u32(deopt_index, (*this).base_data_.entry_count);
        rt::check!(_cmp, V8_Fatal, c"deopt_index < base_data_.entry_count");
        let begin = (*this)
            .deopt_data_
            .begin()
            .add(size_of::<WasmDeoptData>())
            .offset((*this).base_data_.translation_array_size as isize);
        ReadUnalignedValue_WasmDeoptEntry(
            begin.add(size_of::<WasmDeoptEntry>().wrapping_mul(deopt_index as usize)) as usize
        )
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
    pub var_state: vector_LiftoffVarState,
    /// If the trusted_instance is cached in a register additionally to the stack
    /// slot, this register needs to be updated as well.
    pub trusted_instance: Register,
    pub total_frame_size: i32,
}

impl rt::Destroy for LiftoffFrameDescriptionForDeopt {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiftoffFrameDescriptionForDeopt) { LiftoffFrameDescriptionForDeopt::dtor(this) }
}

impl LiftoffFrameDescriptionForDeopt {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            wire_bytes_offset: (*p1).wire_bytes_offset,
            pc_offset: (*p1).pc_offset,
            var_state: vector_LiftoffVarState::__Cr_new_T_8c437(&raw mut (*p1).var_state),
            trusted_instance: (*p1).trusted_instance,
            total_frame_size: (*p1).total_frame_size,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_LiftoffVarState::__Cr_dtor_6810b(&raw mut (*this).var_state); }
}
