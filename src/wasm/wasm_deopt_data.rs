// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-deopt-data.cc, src/wasm/wasm-deopt-data.h

use crate::include::v8_maybe::{Destroy, New};
use crate::lib::deque::{DequeRecyclingZoneAllocator, __deque_iterator, eq_2};
use crate::lib::memory::allocator;
use crate::lib::numeric::accumulate_deoptimization_literal;
use crate::lib::vector::vector;
use crate::src::base::logging::{check_eq_3, check_ge, check_lt_2, v8_fatal};
use crate::src::base::memory::read_unaligned_value_2;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::codegen::x64::register_x64::Register;
use crate::src::copies::base::logging::cmp_ne_impl_deoptimization_literal_kind;
use crate::src::objects::deoptimization_data::{DeoptimizationLiteral, DeoptimizationLiteralKind};
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::zone::zone_containers::ZoneDeque;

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
    pub deopt_data: ConstVector<u8>,
    pub base_data: WasmDeoptData,
}

impl WasmDeoptView {
    #[inline]
    pub unsafe fn new(deopt_data: ConstVector<u8>) -> Self {
        let mut this = Self { deopt_data, base_data: WasmDeoptData::new() };
        if !deopt_data.empty() {
            rt::memcpy_inline(
                &raw mut this.base_data as *mut rt::c_void,
                this.deopt_data.begin() as *const rt::c_void,
                size_of::<WasmDeoptData>(),
            );
        }
        this
    }

    #[inline]
    pub unsafe fn get_deopt_data(this: *const Self) -> *const WasmDeoptData { &raw const (*this).base_data }

    #[inline]
    pub unsafe fn get_translations_array(this: *const Self) -> ConstVector<u8> {
        ConstVector::<u8>::with_data(
            (*this).deopt_data.begin().add(size_of::<WasmDeoptData>()),
            (*this).base_data.translation_array_size as usize,
        )
    }

    #[inline]
    pub unsafe fn get_deopt_entry(this: *const Self, deopt_index: u32) -> WasmDeoptEntry {
        check_lt_2!(deopt_index, (*this).base_data.entry_count, c"deopt_index < base_data_.entry_count");
        let begin = (*this)
            .deopt_data
            .begin()
            .add(size_of::<WasmDeoptData>())
            .offset((*this).base_data.translation_array_size as isize);
        read_unaligned_value_2::<WasmDeoptEntry>(begin.add(size_of::<WasmDeoptEntry>() * deopt_index as usize) as usize)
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
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            wire_bytes_offset: (*other).wire_bytes_offset,
            pc_offset: (*other).pc_offset,
            var_state: vector::<LiftoffVarState, allocator<LiftoffVarState>>::new_move(&raw mut (*other).var_state),
            trusted_instance: (*other).trusted_instance,
            total_frame_size: (*other).total_frame_size,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<LiftoffVarState, allocator<LiftoffVarState>>::destroy(&raw mut (*this).var_state);
    }
}

rt::forward!(LiftoffFrameDescriptionForDeopt as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for LiftoffFrameDescriptionForDeopt {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiftoffFrameDescriptionForDeopt) { LiftoffFrameDescriptionForDeopt::destroy(this) }
}

impl WasmDeoptView {
    pub unsafe fn build_deoptimization_literal_array(
        ret: *mut vector<DeoptimizationLiteral, allocator<DeoptimizationLiteral>>,
        this: *mut Self,
    ) {
        *ret = vector::<DeoptimizationLiteral, allocator<DeoptimizationLiteral>>::with_n(
            (*this).base_data.num_deopt_literals as usize,
        );
        let _deopt_literals = rt::guard(ret);
        let mut buffer = (*this)
            .deopt_data
            .add(size_of::<WasmDeoptData>())
            .add((*this).base_data.translation_array_size as usize)
            .add(size_of::<WasmDeoptEntry>() * (*this).base_data.entry_count as usize);
        let mut i: u32 = 0;
        while i < (*this).base_data.num_deopt_literals {
            ConstVector::<u8>::add_assign(
                &raw mut buffer,
                DeoptimizationLiteral::read(
                    buffer,
                    vector::<DeoptimizationLiteral, allocator<DeoptimizationLiteral>>::data_mut(ret).offset(i as isize),
                ),
            );
            i += 1;
        }
        core::mem::forget(_deopt_literals);
    }
}

impl WasmDeoptDataProcessor {
    pub unsafe fn serialize(
        ret: *mut UniqueArray<u8>,
        deopt_exit_start_offset: i32,
        eager_deopt_count: i32,
        translation_array: ConstVector<u8>,
        deopt_entries: Vector<WasmDeoptEntry>,
        deopt_literals: *const ZoneDeque<DeoptimizationLiteral>,
    ) {
        check_ge!(eager_deopt_count, 0, c"eager_deopt_count >= 0");
        check_eq_3!(
            deopt_entries.size(),
            eager_deopt_count as usize,
            c"deopt_entries.size() == static_cast<size_t>(eager_deopt_count)"
        );
        let mut data = WasmDeoptData::new();
        data.entry_count = eager_deopt_count as u32;
        data.deopt_exit_start_offset = deopt_exit_start_offset;
        data.eager_deopt_count = eager_deopt_count;
        data.num_deopt_literals = DequeRecyclingZoneAllocator::<DeoptimizationLiteral>::size(
            deopt_literals as *const DequeRecyclingZoneAllocator<DeoptimizationLiteral>,
        ) as u32;
        data.translation_array_size = translation_array.size() as u32;
        let translation_array_byte_size = translation_array.size() * size_of::<u8>();
        let deopt_entries_byte_size = deopt_entries.size().wrapping_mul(size_of::<WasmDeoptEntry>());
        let deopt_literals_byte_size = accumulate_deoptimization_literal(
            DequeRecyclingZoneAllocator::<DeoptimizationLiteral>::begin(
                deopt_literals as *const DequeRecyclingZoneAllocator<DeoptimizationLiteral>,
            ),
            DequeRecyclingZoneAllocator::<DeoptimizationLiteral>::end(
                deopt_literals as *const DequeRecyclingZoneAllocator<DeoptimizationLiteral>,
            ),
            0,
            |acc: usize, literal: *const DeoptimizationLiteral| {
                acc.wrapping_add(DeoptimizationLiteral::serialization_size(literal))
            },
        );
        let byte_size: usize = size_of::<WasmDeoptData>()
            .wrapping_add(translation_array_byte_size)
            .wrapping_add(deopt_entries_byte_size)
            .wrapping_add(deopt_literals_byte_size);
        <UniqueArray<u8>>::make(ret, byte_size);
        let _result = rt::guard(ret);
        let mut remaining_buffer = Vector::<u8>::from_span(<UniqueArray<u8>>::as_span(ret));
        rt::memcpy_inline(
            remaining_buffer.begin() as *mut rt::c_void,
            &raw mut data as *const rt::c_void,
            size_of::<WasmDeoptData>(),
        );
        Vector::<u8>::add_assign(&raw mut remaining_buffer, size_of::<WasmDeoptData>());
        rt::memcpy(
            remaining_buffer.begin() as *mut rt::c_void,
            translation_array.data() as *const rt::c_void,
            translation_array_byte_size,
        );
        Vector::<u8>::add_assign(&raw mut remaining_buffer, translation_array_byte_size);
        rt::memcpy(
            remaining_buffer.begin() as *mut rt::c_void,
            deopt_entries.data() as *const rt::c_void,
            deopt_entries_byte_size,
        );
        Vector::<u8>::add_assign(&raw mut remaining_buffer, deopt_entries_byte_size);
        let mut begin = DequeRecyclingZoneAllocator::<DeoptimizationLiteral>::begin(
            deopt_literals as *const DequeRecyclingZoneAllocator<DeoptimizationLiteral>,
        );
        let end = DequeRecyclingZoneAllocator::<DeoptimizationLiteral>::end(
            deopt_literals as *const DequeRecyclingZoneAllocator<DeoptimizationLiteral>,
        );
        while !eq_2::<DeoptimizationLiteral>(begin, end) {
            let literal = begin.deref();
            // We can't serialize objects. Wasm should never contain object literals as
            // it is isolate-independent.
            let _cmp = cmp_ne_impl_deoptimization_literal_kind((*literal).kind(), DeoptimizationLiteralKind::Object);
            rt::check!(_cmp, v8_fatal, c"literal.kind() != DeoptimizationLiteralKind::kObject");
            Vector::<u8>::add_assign(
                &raw mut remaining_buffer,
                DeoptimizationLiteral::write(literal, remaining_buffer),
            );
            __deque_iterator::<DeoptimizationLiteral, *const DeoptimizationLiteral, *const *const DeoptimizationLiteral>::inc::<32>(&raw mut begin);
        }
        core::mem::forget(_result);
    }
}
