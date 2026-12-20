// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/constant-array-builder.cc, src/interpreter/constant-array-builder.h

use crate::lib::__math::traits::isnan_f64;
use crate::lib::__tree::{
    __tree_iterator_26cf, __tree_iterator_3062, __tree_node_954c, __tree_node___value_type_f64_u32_void_ptr,
};
use crate::lib::map::{__Cr_op_eq_T_T_414b9, __map_iterator, map_Tagged_Smi_u32_a618, map_f64_u32_less_f64_d453};
use crate::src::ast::ast_value_factory::{AstBigInt, AstConsString, AstRawString};
use crate::src::ast::scopes::Scope;
use crate::src::base::hashing::base_hash_value_T_275_ea9b3;
use crate::src::base::hashmap::{KeyEqualityMatcher, TemplateHashMapImpl_isize_u32_a66c};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{allocation_type, kBitsPerByte, kMaxUInt32};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle, handle_Smi, handle_Smi_LocalIsolate_ptr};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::interpreter::bytecode_operands::{OperandSize, operand_size};
use crate::src::numbers::conversions::{BigIntLiteral_Isolate, BigIntLiteral_LocalIsolate};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_bb52, TrustedFixedArray, kDefaultMode};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::hole::TheHole;
use crate::src::objects::literal_objects::{ArrayBoilerplateDescription, ObjectBoilerplateDescription};
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::Object;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::slots::MemsetTagged_T;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_MaybeObject, Tagged_Smi};
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use crate::src::zone::zone_containers::{
    ZoneMap_Tagged_Smi_u32, ZoneMap_f64_u32, ZoneVector, ZoneVector_pair_Tagged_Smi_u32,
};

impl ConstantArrayBuilder_ConstantArraySlice {
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        start_index: usize,
        capacity: usize,
        operand_size: OperandSize,
    ) {
        (*this).start_index_ = start_index;
        (*this).capacity_ = capacity;
        (*this).reserved_ = 0;
        (*this).operand_size_ = operand_size;
        (*this).constants_ = ZoneVector::<ConstantArrayBuilder_Entry>::new(zone);
    }

    pub unsafe fn Reserve(this: *mut Self) { (*this).reserved_ = (*this).reserved_.wrapping_add(1); }

    pub unsafe fn Unreserve(this: *mut Self) { (*this).reserved_ = (*this).reserved_.wrapping_sub(1); }

    pub unsafe fn Allocate(this: *mut Self, entry: ConstantArrayBuilder_Entry, count: usize) -> usize {
        let index = ZoneVector::<ConstantArrayBuilder_Entry>::size(&raw const (*this).constants_);
        for _ in 0..count {
            ZoneVector::<ConstantArrayBuilder_Entry>::internal_push_back_T_8c5cf(
                &raw mut (*this).constants_,
                &raw const entry,
            );
        }
        index.wrapping_add(Self::start_index(this))
    }

    pub unsafe fn At(this: *mut Self, index: usize) -> *mut ConstantArrayBuilder_Entry {
        ZoneVector::<ConstantArrayBuilder_Entry>::op_index(
            &raw mut (*this).constants_,
            index.wrapping_sub(Self::start_index(this)),
        )
    }

    pub unsafe fn At_const(this: *const Self, index: usize) -> *const ConstantArrayBuilder_Entry {
        ZoneVector::<ConstantArrayBuilder_Entry>::op_index_const(
            &raw const (*this).constants_,
            index.wrapping_sub(Self::start_index(this)),
        )
    }
}

impl ConstantArrayBuilder {
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        TemplateHashMapImpl_isize_u32_a66c::ctor_u32_T_ZoneAllocationPolicy(
            &raw mut (*this).constants_map_,
            16,
            rt::zeroed!(KeyEqualityMatcher<isize>),
            ZoneAllocationPolicy::new_Zone_ptr(zone),
        );
        ZoneMap_Tagged_Smi_u32::ctor(&raw mut (*this).smi_map_, zone);
        (*this).smi_pairs_ = ZoneVector_pair_Tagged_Smi_u32::new(zone);
        ZoneMap_f64_u32::ctor(&raw mut (*this).heap_number_map_, zone);
        (*this).async_iterator_symbol_ = -1;
        (*this).class_fields_symbol_ = -1;
        (*this).empty_object_boilerplate_description_ = -1;
        (*this).empty_array_boilerplate_description_ = -1;
        (*this).empty_fixed_array_ = -1;
        (*this).iterator_symbol_ = -1;
        (*this).interpreter_trampoline_symbol_ = -1;
        (*this).nan_value_ = -1;
        (*this).idx_slice_[0] = Zone::New_ConstantArraySlice(zone, zone, 0, Self::k8BitCapacity, operand_size::kByte);
        (*this).idx_slice_[1] =
            Zone::New_ConstantArraySlice(zone, zone, Self::k8BitCapacity, Self::k16BitCapacity, operand_size::kShort);
        (*this).idx_slice_[2] = Zone::New_ConstantArraySlice(
            zone,
            zone,
            Self::k8BitCapacity + Self::k16BitCapacity,
            Self::k32BitCapacity,
            operand_size::kQuad,
        );
    }

    /// Returns the number of elements in the array.
    pub unsafe fn size(this: *const Self) -> usize {
        let mut i: usize = rt::len(&raw const (*this).idx_slice_);
        while i > 0 {
            i = i.wrapping_sub(1);
            let slice = *(&raw const (*this).idx_slice_ as *const *mut ConstantArrayBuilder_ConstantArraySlice).add(i);
            if ConstantArrayBuilder_ConstantArraySlice::size(slice) > 0 {
                return ConstantArrayBuilder_ConstantArraySlice::start_index(slice)
                    .wrapping_add(ConstantArrayBuilder_ConstantArraySlice::size(slice));
            }
        }
        ConstantArrayBuilder_ConstantArraySlice::size((*this).idx_slice_[0])
    }

    pub unsafe fn IndexToSlice(this: *const Self, index: usize) -> *mut ConstantArrayBuilder_ConstantArraySlice {
        for slice in rt::values_in(&raw const (*this).idx_slice_) {
            if index <= ConstantArrayBuilder_ConstantArraySlice::max_index(slice) {
                return slice;
            }
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Returns the object, as a handle in |isolate|, that is in the constant pool
    /// array at index |index|. Returns null if there is no handle at this index.
    /// Only expected to be used in tests.
    pub unsafe fn At_Isolate(this: *const Self, index: usize, isolate: *mut Isolate) -> MaybeHandle<Object> {
        let slice = Self::IndexToSlice(this, index) as *const ConstantArrayBuilder_ConstantArraySlice;
        if index
            < ConstantArrayBuilder_ConstantArraySlice::start_index(slice)
                .wrapping_add(ConstantArrayBuilder_ConstantArraySlice::size(slice))
        {
            let entry = ConstantArrayBuilder_ConstantArraySlice::At_const(slice, index);
            if !(*entry).IsDeferred() {
                return MaybeHandle::<Object>::new_T_39::<Object>(ConstantArrayBuilder_Entry::ToHandle_Isolate(
                    entry, isolate,
                ));
            }
        }
        MaybeHandle::<Object>::new()
    }

    pub unsafe fn At_LocalIsolate(this: *const Self, index: usize, isolate: *mut LocalIsolate) -> MaybeHandle<Object> {
        let slice = Self::IndexToSlice(this, index) as *const ConstantArrayBuilder_ConstantArraySlice;
        if index
            < ConstantArrayBuilder_ConstantArraySlice::start_index(slice)
                .wrapping_add(ConstantArrayBuilder_ConstantArraySlice::size(slice))
        {
            let entry = ConstantArrayBuilder_ConstantArraySlice::At_const(slice, index);
            if !(*entry).IsDeferred() {
                return MaybeHandle::<Object>::new_T_39::<Object>(ConstantArrayBuilder_Entry::ToHandle_LocalIsolate(
                    entry, isolate,
                ));
            }
        }
        MaybeHandle::<Object>::new()
    }

    /// Generate a fixed array of constant handles based on inserted objects.
    pub unsafe fn ToFixedArray_Isolate(this: *mut Self, isolate: *mut Isolate) -> Handle<TrustedFixedArray> {
        let array_len = Self::size(this) as u32;
        let fixed_array = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            array_len,
            allocation_type::kTrusted,
        );
        MemsetTagged_T::<CompressedObjectSlot>(
            TaggedArrayBase_bb52::internal_RawFieldOfFirstElement_const_2a123(
                fixed_array.internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_bb52,
            )
            .base,
            Tagged_MaybeObject::internal_new_T_674_e6ea9::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .internal_op_deref_const_a21ff(),
            ),
            array_len as usize,
        );
        let mut array_index: u32 = 0;
        for at_1 in rt::each_in(&raw mut (*this).idx_slice_) {
            let slice = *at_1 as *const ConstantArrayBuilder_ConstantArraySlice;
            // Copy objects from slice into array.
            let mut i: usize = 0;
            while i < ConstantArrayBuilder_ConstantArraySlice::size(slice) {
                let value =
                    DirectHandle::<Object>::internal_new_T_674_f08ef(ConstantArrayBuilder_Entry::ToHandle_Isolate(
                        ConstantArrayBuilder_ConstantArraySlice::At_const(
                            slice,
                            ConstantArrayBuilder_ConstantArraySlice::start_index(slice).wrapping_add(i),
                        ),
                        isolate,
                    ));
                TaggedArrayBase_bb52::internal_set_u32_Tagged_Object_WriteBarrierMode_c304f(
                    fixed_array.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_bb52,
                    array_index,
                    value.internal_op_deref_const_1a7e3(),
                    kDefaultMode,
                );
                array_index = array_index.wrapping_add(1);
                i = i.wrapping_add(1);
            }
            // Leave holes where reservations led to unused slots.
            let padding = ConstantArrayBuilder_ConstantArraySlice::capacity(slice)
                .wrapping_sub(ConstantArrayBuilder_ConstantArraySlice::size(slice));
            if array_len.wrapping_sub(array_index) as usize <= padding {
                break;
            }
            array_index = array_index.wrapping_add(padding as u32);
        }
        fixed_array
    }

    pub unsafe fn ToFixedArray_LocalIsolate(this: *mut Self, isolate: *mut LocalIsolate) -> Handle<TrustedFixedArray> {
        let array_len = Self::size(this) as u32;
        let fixed_array = FactoryBase::<LocalFactory>::internal_NewTrustedFixedArray_u32_AllocationType_5587c(
            LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
            array_len,
            allocation_type::kTrusted,
        );
        MemsetTagged_T::<CompressedObjectSlot>(
            TaggedArrayBase_bb52::internal_RawFieldOfFirstElement_const_2a123(
                fixed_array.internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_bb52,
            )
            .base,
            Tagged_MaybeObject::internal_new_T_674_e6ea9::<TheHole>(
                FactoryBase::<LocalFactory>::internal_the_hole_value_f51a5(
                    LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>
                )
                .internal_op_deref_const_a21ff(),
            ),
            array_len as usize,
        );
        let mut array_index: u32 = 0;
        for at_1 in rt::each_in(&raw mut (*this).idx_slice_) {
            let slice = *at_1 as *const ConstantArrayBuilder_ConstantArraySlice;
            // Copy objects from slice into array.
            let mut i: usize = 0;
            while i < ConstantArrayBuilder_ConstantArraySlice::size(slice) {
                let value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    ConstantArrayBuilder_Entry::ToHandle_LocalIsolate(
                        ConstantArrayBuilder_ConstantArraySlice::At_const(
                            slice,
                            ConstantArrayBuilder_ConstantArraySlice::start_index(slice).wrapping_add(i),
                        ),
                        isolate,
                    ),
                );
                TaggedArrayBase_bb52::internal_set_u32_Tagged_Object_WriteBarrierMode_c304f(
                    fixed_array.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_bb52,
                    array_index,
                    value.internal_op_deref_const_1a7e3(),
                    kDefaultMode,
                );
                array_index = array_index.wrapping_add(1);
                i = i.wrapping_add(1);
            }
            // Leave holes where reservations led to unused slots.
            let padding = ConstantArrayBuilder_ConstantArraySlice::capacity(slice)
                .wrapping_sub(ConstantArrayBuilder_ConstantArraySlice::size(slice));
            if array_len.wrapping_sub(array_index) as usize <= padding {
                break;
            }
            array_index = array_index.wrapping_add(padding as u32);
        }
        fixed_array
    }

    /// Insert an object into the constants array if it is not already present.
    /// Returns the array index associated with the object.
    pub unsafe fn Insert_Tagged_Smi(this: *mut Self, smi: Tagged_Smi) -> usize {
        let entry = map_Tagged_Smi_u32_a618::find_Tagged_Smi_ref(&raw mut (*this).smi_map_.base, &raw const smi);
        if __Cr_op_eq_T_T_414b9::<Tagged_Smi, u32, __tree_node_954c>(
            entry,
            map_Tagged_Smi_u32_a618::end(&raw mut (*this).smi_map_.base),
        ) {
            return Self::AllocateReservedEntry(this, smi) as usize;
        }
        (*__map_iterator::<__tree_iterator_26cf>::__Cr_op_arrow_const_f7497(&raw const entry)).second as usize
    }

    pub unsafe fn Insert(this: *mut Self, number: f64) -> usize {
        if isnan_f64(number) {
            return Self::InsertNaN(this);
        }
        let entry = map_f64_u32_less_f64_d453::find_f64_ref(&raw mut (*this).heap_number_map_.base, &raw const number);
        if __Cr_op_eq_T_T_414b9::<f64, u32, __tree_node___value_type_f64_u32_void_ptr>(
            entry,
            map_f64_u32_less_f64_d453::end(&raw mut (*this).heap_number_map_.base),
        ) {
            let index = Self::AllocateIndex(this, ConstantArrayBuilder_Entry::new_f64(number));
            *map_f64_u32_less_f64_d453::op_index(&raw mut (*this).heap_number_map_.base, &raw const number) = index;
            return index as usize;
        }
        (*__map_iterator::<__tree_iterator_3062>::__Cr_op_arrow_const_f7497(&raw const entry)).second as usize
    }

    pub unsafe fn Insert_AstRawString_ptr(this: *mut Self, mut raw_string: *const AstRawString) -> usize {
        (*TemplateHashMapImpl_isize_u32_a66c::base_LookupOrInsert_Lambda_isize_ref_u32_Lambda_ref_234_e7766(
            &raw mut (*this).constants_map_,
            &(raw_string as usize as isize),
            AstRawString::Hash(raw_string),
            &ConstantArrayBuilder_Insert_Lambda_255 { this_: this, raw_string: &raw mut raw_string },
        ))
        .value as usize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilder_Insert_Lambda_255 {
    pub this_: *mut ConstantArrayBuilder,
    pub raw_string: *mut *const AstRawString,
}

impl ConstantArrayBuilder_Insert_Lambda_255 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> u32 {
        ConstantArrayBuilder::AllocateIndex(
            (*this).this_,
            ConstantArrayBuilder_Entry::new_AstRawString_ptr(*(*this).raw_string),
        )
    }
}

impl ConstantArrayBuilder {
    pub unsafe fn Insert_AstConsString_ptr(this: *mut Self, mut cons_string: *const AstConsString) -> usize {
        let last = AstConsString::last(cons_string);
        let hash: u32 = if last.is_null() { 0 } else { AstRawString::Hash(last) };
        (*TemplateHashMapImpl_isize_u32_a66c::base_LookupOrInsert_Lambda_isize_ref_u32_Lambda_ref_234_f715a(
            &raw mut (*this).constants_map_,
            &(cons_string as usize as isize),
            hash,
            &ConstantArrayBuilder_Insert_Lambda_264 { this_: this, cons_string: &raw mut cons_string },
        ))
        .value as usize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilder_Insert_Lambda_264 {
    pub this_: *mut ConstantArrayBuilder,
    pub cons_string: *mut *const AstConsString,
}

impl ConstantArrayBuilder_Insert_Lambda_264 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> u32 {
        ConstantArrayBuilder::AllocateIndex(
            (*this).this_,
            ConstantArrayBuilder_Entry::new_AstConsString_ptr(*(*this).cons_string),
        )
    }
}

impl ConstantArrayBuilder {
    pub unsafe fn Insert_AstBigInt(this: *mut Self, mut bigint: AstBigInt) -> usize {
        (*TemplateHashMapImpl_isize_u32_a66c::base_LookupOrInsert_Lambda_isize_ref_u32_Lambda_ref_234_1bc2c(
            &raw mut (*this).constants_map_,
            &(bigint.c_str() as usize as isize),
            base_hash_value_T_275_ea9b3::<i8>(bigint.c_str()) as u32,
            &ConstantArrayBuilder_Insert_Lambda_272 { this_: this, bigint: &raw mut bigint },
        ))
        .value as usize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilder_Insert_Lambda_272 {
    pub this_: *mut ConstantArrayBuilder,
    pub bigint: *mut AstBigInt,
}

impl ConstantArrayBuilder_Insert_Lambda_272 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> u32 {
        ConstantArrayBuilder::AllocateIndex((*this).this_, ConstantArrayBuilder_Entry::new_AstBigInt(*(*this).bigint))
    }
}

impl ConstantArrayBuilder {
    pub unsafe fn Insert_Scope_ptr(this: *mut Self, mut scope: *const Scope) -> usize {
        (*TemplateHashMapImpl_isize_u32_a66c::base_LookupOrInsert_Lambda_isize_ref_u32_Lambda_ref_234_2ab44(
            &raw mut (*this).constants_map_,
            &(scope as usize as isize),
            base_hash_value_T_275_ea9b3::<Scope>(scope) as u32,
            &ConstantArrayBuilder_Insert_Lambda_280 { this_: this, scope: &raw mut scope },
        ))
        .value as usize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilder_Insert_Lambda_280 {
    pub this_: *mut ConstantArrayBuilder,
    pub scope: *mut *const Scope,
}

impl ConstantArrayBuilder_Insert_Lambda_280 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> u32 {
        ConstantArrayBuilder::AllocateIndex((*this).this_, ConstantArrayBuilder_Entry::new_Scope_ptr(*(*this).scope))
    }
}

impl ConstantArrayBuilder {
    pub unsafe fn InsertAsyncIteratorSymbol(this: *mut Self) -> usize {
        if (*this).async_iterator_symbol_ < 0 {
            (*this).async_iterator_symbol_ =
                Self::AllocateIndex(this, ConstantArrayBuilder_Entry::AsyncIteratorSymbol()) as i32;
        }
        (*this).async_iterator_symbol_ as usize
    }

    pub unsafe fn InsertClassFieldsSymbol(this: *mut Self) -> usize {
        if (*this).class_fields_symbol_ < 0 {
            (*this).class_fields_symbol_ =
                Self::AllocateIndex(this, ConstantArrayBuilder_Entry::ClassFieldsSymbol()) as i32;
        }
        (*this).class_fields_symbol_ as usize
    }

    pub unsafe fn InsertEmptyArrayBoilerplateDescription(this: *mut Self) -> usize {
        if (*this).empty_array_boilerplate_description_ < 0 {
            (*this).empty_array_boilerplate_description_ =
                Self::AllocateIndex(this, ConstantArrayBuilder_Entry::EmptyArrayBoilerplateDescription()) as i32;
        }
        (*this).empty_array_boilerplate_description_ as usize
    }

    pub unsafe fn InsertEmptyFixedArray(this: *mut Self) -> usize {
        if (*this).empty_fixed_array_ < 0 {
            (*this).empty_fixed_array_ =
                Self::AllocateIndex(this, ConstantArrayBuilder_Entry::EmptyFixedArray()) as i32;
        }
        (*this).empty_fixed_array_ as usize
    }

    pub unsafe fn InsertEmptyObjectBoilerplateDescription(this: *mut Self) -> usize {
        if (*this).empty_object_boilerplate_description_ < 0 {
            (*this).empty_object_boilerplate_description_ =
                Self::AllocateIndex(this, ConstantArrayBuilder_Entry::EmptyObjectBoilerplateDescription()) as i32;
        }
        (*this).empty_object_boilerplate_description_ as usize
    }

    pub unsafe fn InsertInterpreterTrampolineSymbol(this: *mut Self) -> usize {
        if (*this).interpreter_trampoline_symbol_ < 0 {
            (*this).interpreter_trampoline_symbol_ =
                Self::AllocateIndex(this, ConstantArrayBuilder_Entry::InterpreterTrampolineSymbol()) as i32;
        }
        (*this).interpreter_trampoline_symbol_ as usize
    }

    pub unsafe fn InsertIteratorSymbol(this: *mut Self) -> usize {
        if (*this).iterator_symbol_ < 0 {
            (*this).iterator_symbol_ = Self::AllocateIndex(this, ConstantArrayBuilder_Entry::IteratorSymbol()) as i32;
        }
        (*this).iterator_symbol_ as usize
    }

    pub unsafe fn InsertNaN(this: *mut Self) -> usize {
        if (*this).nan_value_ < 0 {
            (*this).nan_value_ = Self::AllocateIndex(this, ConstantArrayBuilder_Entry::NaN()) as i32;
        }
        (*this).nan_value_ as usize
    }

    pub unsafe fn AllocateIndex(this: *mut Self, entry: ConstantArrayBuilder_Entry) -> u32 {
        Self::AllocateIndexArray(this, entry, 1)
    }

    pub unsafe fn AllocateIndexArray(this: *mut Self, entry: ConstantArrayBuilder_Entry, count: usize) -> u32 {
        let mut i: usize = 0;
        while i < rt::len(&raw const (*this).idx_slice_) {
            if ConstantArrayBuilder_ConstantArraySlice::available(
                *(&raw mut (*this).idx_slice_ as *mut *mut ConstantArrayBuilder_ConstantArraySlice).add(i),
            ) >= count
            {
                return ConstantArrayBuilder_ConstantArraySlice::Allocate(
                    *(&raw mut (*this).idx_slice_ as *mut *mut ConstantArrayBuilder_ConstantArraySlice).add(i),
                    entry,
                    count,
                ) as u32;
            }
            i = i.wrapping_add(1);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn OperandSizeToSlice(
        this: *const Self,
        operand_size: OperandSize,
    ) -> *mut ConstantArrayBuilder_ConstantArraySlice {
        let mut slice: *mut ConstantArrayBuilder_ConstantArraySlice =
            std::ptr::null_mut::<ConstantArrayBuilder_ConstantArraySlice>();
        match operand_size {
            operand_size::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            operand_size::kByte => {
                slice = (*this).idx_slice_[0];
            }
            operand_size::kShort => {
                slice = (*this).idx_slice_[1];
            }
            operand_size::kQuad => {
                slice = (*this).idx_slice_[2];
            }
            _ => {}
        }
        slice
    }

    /// Inserts an empty entry and returns the array index associated with the
    /// reservation. The entry's handle value can be inserted by calling
    /// SetDeferredAt().
    pub unsafe fn InsertDeferred(this: *mut Self) -> usize {
        Self::AllocateIndex(this, ConstantArrayBuilder_Entry::Deferred()) as usize
    }

    /// Inserts |size| consecutive empty entries and returns the array index
    /// associated with the first reservation. Each entry's Smi value can be
    /// inserted by calling SetJumpTableSmi().
    pub unsafe fn InsertJumpTable(this: *mut Self, size: usize) -> usize {
        Self::AllocateIndexArray(this, ConstantArrayBuilder_Entry::UninitializedJumpTableSmi(), size) as usize
    }

    /// Sets the deferred value at |index| to |object|.
    pub unsafe fn SetDeferredAt(this: *mut Self, index: usize, object: Handle<Object>) {
        let slice = Self::IndexToSlice(this, index);
        ConstantArrayBuilder_Entry::SetDeferred(ConstantArrayBuilder_ConstantArraySlice::At(slice, index), object);
    }

    /// Sets the jump table entry at |index| to |smi|. Note that |index| is the
    /// constant pool index, not the switch case value.
    pub unsafe fn SetJumpTableSmi(this: *mut Self, index: usize, mut smi: Tagged_Smi) {
        let slice = Self::IndexToSlice(this, index);
        // Allow others to reuse these Smis, but insert using emplace to avoid
        // overwriting existing values in the Smi map (which may have a smaller
        // operand size).
        map_Tagged_Smi_u32_a618::emplace_Tagged_Smi_ref_u32(
            &raw mut (*this).smi_map_.base,
            &raw mut smi,
            &mut (index as u32),
        );
        ConstantArrayBuilder_Entry::SetJumpTableSmi(ConstantArrayBuilder_ConstantArraySlice::At(slice, index), smi);
    }

    /// Creates a reserved entry in the constant pool and returns
    /// the size of the operand that'll be required to hold the entry
    /// when committed.
    pub unsafe fn CreateReservedEntry(this: *mut Self, minimum_operand_size: OperandSize) -> OperandSize {
        let mut i: usize = 0;
        while i < rt::len(&raw const (*this).idx_slice_) {
            if ConstantArrayBuilder_ConstantArraySlice::available(
                *(&raw mut (*this).idx_slice_ as *mut *mut ConstantArrayBuilder_ConstantArraySlice).add(i),
            ) > 0
                && ConstantArrayBuilder_ConstantArraySlice::operand_size(
                    *(&raw mut (*this).idx_slice_ as *mut *mut ConstantArrayBuilder_ConstantArraySlice).add(i),
                ) >= minimum_operand_size
            {
                ConstantArrayBuilder_ConstantArraySlice::Reserve(
                    *(&raw mut (*this).idx_slice_ as *mut *mut ConstantArrayBuilder_ConstantArraySlice).add(i),
                );
                return ConstantArrayBuilder_ConstantArraySlice::operand_size(
                    *(&raw mut (*this).idx_slice_ as *mut *mut ConstantArrayBuilder_ConstantArraySlice).add(i),
                );
            }
            i = i.wrapping_add(1);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn AllocateReservedEntry(this: *mut Self, value: Tagged_Smi) -> u32 {
        let index = Self::AllocateIndex(this, ConstantArrayBuilder_Entry::new_Tagged_Smi(value));
        *map_Tagged_Smi_u32_a618::op_index_Tagged_Smi_ref(&raw mut (*this).smi_map_.base, &raw const value) = index;
        index
    }

    /// Commit reserved entry and returns the constant pool index for the
    /// SMI value.
    pub unsafe fn CommitReservedEntry(this: *mut Self, operand_size: OperandSize, value: Tagged_Smi) -> usize {
        Self::DiscardReservedEntry(this, operand_size);
        let entry = map_Tagged_Smi_u32_a618::find_Tagged_Smi_ref(&raw mut (*this).smi_map_.base, &raw const value);
        let mut index: usize;
        if __Cr_op_eq_T_T_414b9::<Tagged_Smi, u32, __tree_node_954c>(
            entry,
            map_Tagged_Smi_u32_a618::end(&raw mut (*this).smi_map_.base),
        ) {
            index = Self::AllocateReservedEntry(this, value) as usize;
        } else {
            let slice = Self::OperandSizeToSlice(this, operand_size);
            index =
                (*__map_iterator::<__tree_iterator_26cf>::__Cr_op_arrow_const_f7497(&raw const entry)).second as usize;
            if index > ConstantArrayBuilder_ConstantArraySlice::max_index(slice) {
                // The object is already in the constant array, but may have an
                // index too big for the reserved operand_size. So, duplicate
                // entry with the smaller operand size.
                index = Self::AllocateReservedEntry(this, value) as usize;
            }
        }
        index
    }

    /// Discards constant pool reservation.
    pub unsafe fn DiscardReservedEntry(this: *mut Self, operand_size: OperandSize) {
        ConstantArrayBuilder_ConstantArraySlice::Unreserve(Self::OperandSizeToSlice(this, operand_size));
    }
}

impl ConstantArrayBuilder_Entry {
    pub unsafe fn ToHandle_Isolate(this: *const Self, isolate: *mut Isolate) -> Handle<Object> {
        match (*this).tag_ {
            constant_array_builder_entry_tag::kDeferred => {
                // We shouldn't have any deferred entries by now.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            constant_array_builder_entry_tag::kHandle => return (*this).handle_,
            constant_array_builder_entry_tag::kSmi | constant_array_builder_entry_tag::kJumpTableSmi => {
                return Handle::<Object>::new_T_172::<Smi>(handle_Smi(*(*this).smi_(), isolate));
            }
            constant_array_builder_entry_tag::kUninitializedJumpTableSmi => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            constant_array_builder_entry_tag::kRawString => {
                return Handle::<Object>::new_T_172::<InternalizedString>(AstRawString::string(*(*this).raw_string_()));
            }
            constant_array_builder_entry_tag::kConsString => {
                return Handle::<Object>::new_T_172::<String_>(AstConsString::AllocateFlat_Isolate(
                    *(*this).cons_string_(),
                    isolate,
                ));
            }
            constant_array_builder_entry_tag::kHeapNumber => {
                return Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<1>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        *(*this).heap_number_(),
                    ),
                );
            }
            constant_array_builder_entry_tag::kBigInt => {
                // This should never fail: the parser will never create a BigInt
                // literal that cannot be allocated.
                return Handle::<Object>::new_T_172::<BigInt>(
                    BigIntLiteral_Isolate(isolate, (*(*this).bigint_()).c_str()).ToHandleChecked(),
                );
            }
            constant_array_builder_entry_tag::kScope => {
                return Handle::<Object>::new_T_172::<ScopeInfo>(Scope::scope_info(*(*this).scope_()));
            }
            constant_array_builder_entry_tag::kAsyncIteratorSymbol => {
                return Handle::<Object>::new_T_172::<Symbol>(
                    FactoryBase::<Factory>::internal_async_iterator_symbol_2dd71(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            constant_array_builder_entry_tag::kClassFieldsSymbol => {
                return Handle::<Object>::new_T_172::<Symbol>(
                    FactoryBase::<Factory>::internal_class_fields_symbol_0dead(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            constant_array_builder_entry_tag::kEmptyObjectBoilerplateDescription => {
                return Handle::<Object>::new_T_172::<ObjectBoilerplateDescription>(
                    FactoryBase::<Factory>::internal_empty_object_boilerplate_description_6aae4(Isolate::factory(
                        isolate,
                    )
                        as *mut FactoryBase<Factory>),
                );
            }
            constant_array_builder_entry_tag::kEmptyArrayBoilerplateDescription => {
                return Handle::<Object>::new_T_172::<ArrayBoilerplateDescription>(
                    FactoryBase::<Factory>::internal_empty_array_boilerplate_description_8d682(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    ),
                );
            }
            constant_array_builder_entry_tag::kEmptyFixedArray => {
                return Handle::<Object>::new_T_172::<FixedArray>(
                    FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            constant_array_builder_entry_tag::kIteratorSymbol => {
                return Handle::<Object>::new_T_172::<Symbol>(FactoryBase::<Factory>::internal_iterator_symbol_b0d00(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ));
            }
            constant_array_builder_entry_tag::kInterpreterTrampolineSymbol => {
                return Handle::<Object>::new_T_172::<Symbol>(
                    FactoryBase::<Factory>::internal_interpreter_trampoline_symbol_0f875(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            constant_array_builder_entry_tag::kNaN => {
                return Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::internal_nan_value_cf2f3(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ));
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ToHandle_LocalIsolate(this: *const Self, isolate: *mut LocalIsolate) -> Handle<Object> {
        match (*this).tag_ {
            constant_array_builder_entry_tag::kDeferred => {
                // We shouldn't have any deferred entries by now.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            constant_array_builder_entry_tag::kHandle => return (*this).handle_,
            constant_array_builder_entry_tag::kSmi | constant_array_builder_entry_tag::kJumpTableSmi => {
                return Handle::<Object>::new_T_172::<Smi>(handle_Smi_LocalIsolate_ptr(*(*this).smi_(), isolate));
            }
            constant_array_builder_entry_tag::kUninitializedJumpTableSmi => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            constant_array_builder_entry_tag::kRawString => {
                return Handle::<Object>::new_T_172::<InternalizedString>(AstRawString::string(*(*this).raw_string_()));
            }
            constant_array_builder_entry_tag::kConsString => {
                return Handle::<Object>::new_T_172::<String_>(AstConsString::AllocateFlat_LocalIsolate(
                    *(*this).cons_string_(),
                    isolate,
                ));
            }
            constant_array_builder_entry_tag::kHeapNumber => {
                return Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<LocalFactory>::NewNumber_1(
                        LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                        *(*this).heap_number_(),
                    ),
                );
            }
            constant_array_builder_entry_tag::kBigInt => {
                // This should never fail: the parser will never create a BigInt
                // literal that cannot be allocated.
                return Handle::<Object>::new_T_172::<BigInt>(
                    BigIntLiteral_LocalIsolate(isolate, (*(*this).bigint_()).c_str()).ToHandleChecked(),
                );
            }
            constant_array_builder_entry_tag::kScope => {
                return Handle::<Object>::new_T_172::<ScopeInfo>(Scope::scope_info(*(*this).scope_()));
            }
            constant_array_builder_entry_tag::kAsyncIteratorSymbol => {
                return Handle::<Object>::new_T_172::<Symbol>(
                    FactoryBase::<LocalFactory>::internal_async_iterator_symbol_329fc(
                        LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>
                    ),
                );
            }
            constant_array_builder_entry_tag::kClassFieldsSymbol => {
                return Handle::<Object>::new_T_172::<Symbol>(
                    FactoryBase::<LocalFactory>::internal_class_fields_symbol_5c34a(
                        LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>
                    ),
                );
            }
            constant_array_builder_entry_tag::kEmptyObjectBoilerplateDescription => {
                return Handle::<Object>::new_T_172::<ObjectBoilerplateDescription>(
                    FactoryBase::<LocalFactory>::internal_empty_object_boilerplate_description_50a13(
                        LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                    ),
                );
            }
            constant_array_builder_entry_tag::kEmptyArrayBoilerplateDescription => {
                return Handle::<Object>::new_T_172::<ArrayBoilerplateDescription>(
                    FactoryBase::<LocalFactory>::internal_empty_array_boilerplate_description_1c0e1(
                        LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                    ),
                );
            }
            constant_array_builder_entry_tag::kEmptyFixedArray => {
                return Handle::<Object>::new_T_172::<FixedArray>(
                    FactoryBase::<LocalFactory>::internal_empty_fixed_array_a6cf8(
                        LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>
                    ),
                );
            }
            constant_array_builder_entry_tag::kIteratorSymbol => {
                return Handle::<Object>::new_T_172::<Symbol>(
                    FactoryBase::<LocalFactory>::internal_iterator_symbol_2f42e(
                        LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>
                    ),
                );
            }
            constant_array_builder_entry_tag::kInterpreterTrampolineSymbol => {
                return Handle::<Object>::new_T_172::<Symbol>(
                    FactoryBase::<LocalFactory>::internal_interpreter_trampoline_symbol_3da41(LocalIsolate::factory(
                        isolate,
                    )
                        as *mut FactoryBase<LocalFactory>),
                );
            }
            constant_array_builder_entry_tag::kNaN => {
                return Handle::<Object>::new_T_172::<HeapNumber>(
                    FactoryBase::<LocalFactory>::internal_nan_value_04a48(
                        LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>
                    ),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

/// A helper class for constructing constant arrays for the
/// interpreter. Each instance of this class is intended to be used to
/// generate exactly one FixedArray of constants via the ToFixedArray
/// method.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilder {
    pub idx_slice_: [*mut ConstantArrayBuilder_ConstantArraySlice; 3],
    pub constants_map_: TemplateHashMapImpl_isize_u32_a66c,
    pub smi_map_: ZoneMap_Tagged_Smi_u32,
    pub smi_pairs_: ZoneVector_pair_Tagged_Smi_u32,
    pub heap_number_map_: ZoneMap_f64_u32,
    pub async_iterator_symbol_: i32,
    pub class_fields_symbol_: i32,
    pub empty_object_boilerplate_description_: i32,
    pub empty_array_boilerplate_description_: i32,
    pub empty_fixed_array_: i32,
    pub iterator_symbol_: i32,
    pub interpreter_trampoline_symbol_: i32,
    pub nan_value_: i32,
}

impl rt::Destroy for ConstantArrayBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstantArrayBuilder) { ConstantArrayBuilder::dtor(this) }
}

impl ConstantArrayBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneMap_f64_u32::dtor(&raw mut (*this).heap_number_map_);
        ZoneMap_Tagged_Smi_u32::dtor(&raw mut (*this).smi_map_);
    }

    /// Capacity of the 8-bit operand slice.
    pub const k8BitCapacity: usize = (1u32 << kBitsPerByte) as usize;

    /// Capacity of the 16-bit operand slice.
    pub const k16BitCapacity: usize = (1u32 << (2 * kBitsPerByte)) as usize - Self::k8BitCapacity;

    /// Capacity of the 32-bit operand slice.
    pub const k32BitCapacity: usize = kMaxUInt32 as usize - Self::k16BitCapacity - Self::k8BitCapacity + 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilder_Entry {
    pub handle_: Handle<Object>,
    pub tag_: ConstantArrayBuilder_Entry_Tag,
}

impl ConstantArrayBuilder_Entry {
    #[inline(always)]
    pub unsafe fn smi_(&self) -> *mut Tagged_Smi { &raw const *self as *mut Tagged_Smi }

    #[inline(always)]
    pub unsafe fn heap_number_(&self) -> *mut f64 { &raw const *self as *mut f64 }

    #[inline(always)]
    pub unsafe fn raw_string_(&self) -> *mut *const AstRawString { &raw const *self as *mut *const AstRawString }

    #[inline(always)]
    pub unsafe fn cons_string_(&self) -> *mut *const AstConsString { &raw const *self as *mut *const AstConsString }

    #[inline(always)]
    pub unsafe fn bigint_(&self) -> *mut AstBigInt { &raw const *self as *mut AstBigInt }

    #[inline(always)]
    pub unsafe fn scope_(&self) -> *mut *const Scope { &raw const *self as *mut *const Scope }
}

impl ConstantArrayBuilder_Entry {
    #[inline]
    pub unsafe fn new_Tagged_Smi(smi: Tagged_Smi) -> Self {
        let mut this = Self { handle_: rt::room!(Handle<Object>), tag_: constant_array_builder_entry_tag::kSmi };
        *this.smi_() = smi;
        this
    }

    #[inline]
    pub unsafe fn new_f64(heap_number: f64) -> Self {
        let mut this = Self { handle_: rt::room!(Handle<Object>), tag_: constant_array_builder_entry_tag::kHeapNumber };
        *this.heap_number_() = heap_number;
        this
    }

    #[inline]
    pub unsafe fn new_AstRawString_ptr(raw_string: *const AstRawString) -> Self {
        let mut this = Self { handle_: rt::room!(Handle<Object>), tag_: constant_array_builder_entry_tag::kRawString };
        *this.raw_string_() = raw_string;
        this
    }

    #[inline]
    pub unsafe fn new_AstConsString_ptr(cons_string: *const AstConsString) -> Self {
        let mut this = Self { handle_: rt::room!(Handle<Object>), tag_: constant_array_builder_entry_tag::kConsString };
        *this.cons_string_() = cons_string;
        this
    }

    #[inline]
    pub unsafe fn new_AstBigInt(bigint: AstBigInt) -> Self {
        let mut this = Self { handle_: rt::room!(Handle<Object>), tag_: constant_array_builder_entry_tag::kBigInt };
        *this.bigint_() = bigint;
        this
    }

    #[inline]
    pub unsafe fn new_Scope_ptr(scope: *const Scope) -> Self {
        let mut this = Self { handle_: rt::room!(Handle<Object>), tag_: constant_array_builder_entry_tag::kScope };
        *this.scope_() = scope;
        this
    }

    #[inline]
    pub unsafe fn AsyncIteratorSymbol() -> Self { Self::new(constant_array_builder_entry_tag::kAsyncIteratorSymbol) }

    #[inline]
    pub unsafe fn ClassFieldsSymbol() -> Self { Self::new(constant_array_builder_entry_tag::kClassFieldsSymbol) }

    #[inline]
    pub unsafe fn EmptyArrayBoilerplateDescription() -> Self {
        Self::new(constant_array_builder_entry_tag::kEmptyArrayBoilerplateDescription)
    }

    #[inline]
    pub unsafe fn EmptyFixedArray() -> Self { Self::new(constant_array_builder_entry_tag::kEmptyFixedArray) }

    #[inline]
    pub unsafe fn EmptyObjectBoilerplateDescription() -> Self {
        Self::new(constant_array_builder_entry_tag::kEmptyObjectBoilerplateDescription)
    }

    #[inline]
    pub unsafe fn InterpreterTrampolineSymbol() -> Self {
        Self::new(constant_array_builder_entry_tag::kInterpreterTrampolineSymbol)
    }

    #[inline]
    pub unsafe fn IteratorSymbol() -> Self { Self::new(constant_array_builder_entry_tag::kIteratorSymbol) }

    #[inline]
    pub unsafe fn NaN() -> Self { Self::new(constant_array_builder_entry_tag::kNaN) }

    #[inline]
    pub unsafe fn Deferred() -> Self { Self::new(constant_array_builder_entry_tag::kDeferred) }

    #[inline]
    pub unsafe fn UninitializedJumpTableSmi() -> Self {
        Self::new(constant_array_builder_entry_tag::kUninitializedJumpTableSmi)
    }

    #[inline]
    pub unsafe fn IsDeferred(self) -> bool { self.tag_ == constant_array_builder_entry_tag::kDeferred }

    #[inline]
    pub unsafe fn SetDeferred(this: *mut Self, handle: Handle<Object>) {
        (*this).tag_ = constant_array_builder_entry_tag::kHandle;
        (*this).handle_ = handle;
    }

    #[inline]
    pub unsafe fn SetJumpTableSmi(this: *mut Self, smi: Tagged_Smi) {
        (*this).tag_ = constant_array_builder_entry_tag::kJumpTableSmi;
        *(*this).smi_() = smi;
    }

    #[inline]
    pub unsafe fn new(tag: ConstantArrayBuilder_Entry_Tag) -> Self {
        Self { handle_: rt::room!(Handle<Object>), tag_: tag }
    }
}

pub type ConstantArrayBuilder_Entry_Tag = u8;
pub mod constant_array_builder_entry_tag {
    pub const kDeferred: u8 = 0;
    pub const kHandle: u8 = 1;
    pub const kSmi: u8 = 2;
    pub const kRawString: u8 = 3;
    pub const kConsString: u8 = 4;
    pub const kHeapNumber: u8 = 5;
    pub const kBigInt: u8 = 6;
    pub const kScope: u8 = 7;
    pub const kUninitializedJumpTableSmi: u8 = 8;
    pub const kJumpTableSmi: u8 = 9;
    pub const kAsyncIteratorSymbol: u8 = 10;
    pub const kClassFieldsSymbol: u8 = 11;
    pub const kEmptyObjectBoilerplateDescription: u8 = 12;
    pub const kEmptyArrayBoilerplateDescription: u8 = 13;
    pub const kEmptyFixedArray: u8 = 14;
    pub const kIteratorSymbol: u8 = 15;
    pub const kInterpreterTrampolineSymbol: u8 = 16;
    pub const kNaN: u8 = 17;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilder_ConstantArraySlice {
    pub start_index_: usize,
    pub capacity_: usize,
    pub reserved_: usize,
    pub operand_size_: OperandSize,
    pub constants_: ZoneVector<ConstantArrayBuilder_Entry>,
}

impl ConstantArrayBuilder_ConstantArraySlice {
    #[inline]
    pub unsafe fn available(this: *const Self) -> usize {
        Self::capacity(this).wrapping_sub(Self::reserved(this)).wrapping_sub(Self::size(this))
    }

    #[inline]
    pub unsafe fn reserved(this: *const Self) -> usize { (*this).reserved_ }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).capacity_ }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        ZoneVector::<ConstantArrayBuilder_Entry>::size(&raw const (*this).constants_)
    }

    #[inline]
    pub unsafe fn start_index(this: *const Self) -> usize { (*this).start_index_ }

    #[inline]
    pub unsafe fn max_index(this: *const Self) -> usize {
        (*this).start_index_.wrapping_add(Self::capacity(this)).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn operand_size(this: *const Self) -> OperandSize { (*this).operand_size_ }
}
