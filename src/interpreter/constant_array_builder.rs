// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/constant-array-builder.cc, src/interpreter/constant-array-builder.h

use crate::lib::__math::traits::isnan_f64;
use crate::src::ast::ast_value_factory::{AstBigInt, AstConsString, AstRawString};
use crate::src::ast::scopes::Scope;
use crate::src::base::hashmap::{KeyEqualityMatcher_isize, TemplateHashMapImpl_isize_u32_a66c};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{allocation_type, kBitsPerByte, kMaxUInt32};
use crate::src::copies::base::hashing::{hash_value_const_Scope, hash_value_const_i8};
use crate::src::copies::lib::map::{
    __map_iterator_5295, __map_iterator_d8a7, map_Tagged_Smi_u32_a618, map_f64_u32_less_f64_d453,
    op_eq___map_iterator_5295_ref, op_eq___map_iterator_d8a7_ref,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{
    DirectHandle_Object, Handle_Object, Handle_TrustedFixedArray, handle_Smi, handle_Smi_LocalIsolate_ptr,
};
use crate::src::handles::maybe_handles::MaybeHandle_Object;
use crate::src::heap::factory_base::{FactoryBase_Factory, FactoryBase_LocalFactory};
use crate::src::interpreter::bytecode_operands::{OperandSize, operand_size};
use crate::src::numbers::conversions::{BigIntLiteral_Isolate, BigIntLiteral_LocalIsolate};
use crate::src::objects::fixed_array::TaggedArrayBase_bb52;
use crate::src::objects::slots::MemsetTagged_CompressedObjectSlot;
use crate::src::objects::tagged::{Tagged_MaybeObject, Tagged_Smi};
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use crate::src::zone::zone_containers::{
    ZoneMap_Tagged_Smi_u32, ZoneMap_f64_u32, ZoneVector_pair_Tagged_Smi_u32, internal_ZoneVector_Entry_22a65,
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
        (*this).constants_ = internal_ZoneVector_Entry_22a65::new(zone);
    }

    pub unsafe fn Reserve(this: *mut Self) { (*this).reserved_ = (*this).reserved_.wrapping_add(1); }

    pub unsafe fn Unreserve(this: *mut Self) { (*this).reserved_ = (*this).reserved_.wrapping_sub(1); }

    pub unsafe fn Allocate(this: *mut Self, entry: ConstantArrayBuilder_Entry, count: usize) -> usize {
        let index = internal_ZoneVector_Entry_22a65::size(&raw const (*this).constants_);
        for _ in 0..count {
            internal_ZoneVector_Entry_22a65::push_back(&raw mut (*this).constants_, &raw const entry);
        }
        index.wrapping_add(Self::start_index(this))
    }

    pub unsafe fn At(this: *mut Self, index: usize) -> *mut ConstantArrayBuilder_Entry {
        internal_ZoneVector_Entry_22a65::op_index(
            &raw mut (*this).constants_,
            index.wrapping_sub(Self::start_index(this)),
        )
    }

    pub unsafe fn At_const(this: *const Self, index: usize) -> *const ConstantArrayBuilder_Entry {
        internal_ZoneVector_Entry_22a65::op_index_const(
            &raw const (*this).constants_,
            index.wrapping_sub(Self::start_index(this)),
        )
    }
}

impl ConstantArrayBuilder {
    pub unsafe fn ctor(this: *mut Self, mut zone: *mut Zone) {
        TemplateHashMapImpl_isize_u32_a66c::ctor(
            &raw mut (*this).constants_map_,
            16,
            rt::zeroed!(KeyEqualityMatcher_isize),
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
        (*this).idx_slice_[0] = Zone::New_6f66(
            zone,
            &raw mut zone,
            &mut 0,
            ConstantArrayBuilder_k8BitCapacity_.p(),
            &mut operand_size::kByte,
        );
        (*this).idx_slice_[1] = Zone::New_7f07(
            zone,
            &raw mut zone,
            ConstantArrayBuilder_k8BitCapacity_.p(),
            ConstantArrayBuilder_k16BitCapacity_.p(),
            &mut operand_size::kShort,
        );
        (*this).idx_slice_[2] = Zone::New_f0c6(
            zone,
            &raw mut zone,
            &mut (Self::k8BitCapacity + Self::k16BitCapacity),
            ConstantArrayBuilder_k32BitCapacity_.p(),
            &mut operand_size::kQuad,
        );
    }

    pub unsafe fn size(this: *const Self) -> usize {
        let mut i: usize = size_of::<[i8; 3]>();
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

    pub unsafe fn At_Isolate(this: *const Self, index: usize, isolate: *mut Isolate) -> MaybeHandle_Object {
        let slice = Self::IndexToSlice(this, index) as *const ConstantArrayBuilder_ConstantArraySlice;
        if index
            < ConstantArrayBuilder_ConstantArraySlice::start_index(slice)
                .wrapping_add(ConstantArrayBuilder_ConstantArraySlice::size(slice))
        {
            let entry: *const ConstantArrayBuilder_Entry =
                ConstantArrayBuilder_ConstantArraySlice::At_const(slice, index);
            if !(*entry).IsDeferred() {
                return MaybeHandle_Object::new_Object(ConstantArrayBuilder_Entry::ToHandle_Isolate(entry, isolate));
            }
        }
        MaybeHandle_Object::new()
    }

    pub unsafe fn At_LocalIsolate(this: *const Self, index: usize, isolate: *mut LocalIsolate) -> MaybeHandle_Object {
        let slice = Self::IndexToSlice(this, index) as *const ConstantArrayBuilder_ConstantArraySlice;
        if index
            < ConstantArrayBuilder_ConstantArraySlice::start_index(slice)
                .wrapping_add(ConstantArrayBuilder_ConstantArraySlice::size(slice))
        {
            let entry: *const ConstantArrayBuilder_Entry =
                ConstantArrayBuilder_ConstantArraySlice::At_const(slice, index);
            if !(*entry).IsDeferred() {
                return MaybeHandle_Object::new_Object(ConstantArrayBuilder_Entry::ToHandle_LocalIsolate(
                    entry, isolate,
                ));
            }
        }
        MaybeHandle_Object::new()
    }

    pub unsafe fn ToFixedArray_Isolate(this: *mut Self, isolate: *mut Isolate) -> Handle_TrustedFixedArray {
        let array_len = Self::size(this) as u32;
        let fixed_array = FactoryBase_Factory::NewTrustedFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            array_len,
            allocation_type::kTrusted,
        );
        MemsetTagged_CompressedObjectSlot(
            TaggedArrayBase_bb52::RawFieldOfFirstElement(
                fixed_array.op_arrow().op_arrow() as *const TaggedArrayBase_bb52
            )
            .base,
            Tagged_MaybeObject::new_TheHole(
                FactoryBase_Factory::the_hole_value(Isolate::factory(isolate) as *mut FactoryBase_Factory).op_deref(),
            ),
            array_len as usize,
        );
        let mut array_index: u32 = 0;
        for at_1 in rt::each_in(&raw mut (*this).idx_slice_) {
            let slice = *at_1 as *const ConstantArrayBuilder_ConstantArraySlice;
            // Copy objects from slice into array.
            let mut i: usize = 0;
            while i < ConstantArrayBuilder_ConstantArraySlice::size(slice) {
                let value = DirectHandle_Object::new_Object(ConstantArrayBuilder_Entry::ToHandle_Isolate(
                    ConstantArrayBuilder_ConstantArraySlice::At_const(
                        slice,
                        ConstantArrayBuilder_ConstantArraySlice::start_index(slice).wrapping_add(i),
                    ),
                    isolate,
                ));
                TaggedArrayBase_bb52::set(
                    fixed_array.op_arrow().op_arrow() as *mut TaggedArrayBase_bb52,
                    array_index,
                    value.op_deref(),
                    TaggedArrayBase_bb52::kDefaultMode,
                );
                array_index = array_index.wrapping_add(1);
                i = i.wrapping_add(1);
            }
            // Leave holes where reservations led to unused slots.
            let padding: usize = ConstantArrayBuilder_ConstantArraySlice::capacity(slice)
                .wrapping_sub(ConstantArrayBuilder_ConstantArraySlice::size(slice));
            if array_len.wrapping_sub(array_index) as usize <= padding {
                break;
            }
            array_index = array_index.wrapping_add(padding as u32);
        }
        fixed_array
    }

    pub unsafe fn ToFixedArray_LocalIsolate(this: *mut Self, isolate: *mut LocalIsolate) -> Handle_TrustedFixedArray {
        let array_len = Self::size(this) as u32;
        let fixed_array = FactoryBase_LocalFactory::NewTrustedFixedArray(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            array_len,
            allocation_type::kTrusted,
        );
        MemsetTagged_CompressedObjectSlot(
            TaggedArrayBase_bb52::RawFieldOfFirstElement(
                fixed_array.op_arrow().op_arrow() as *const TaggedArrayBase_bb52
            )
            .base,
            Tagged_MaybeObject::new_TheHole(
                FactoryBase_LocalFactory::the_hole_value(
                    LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory
                )
                .op_deref(),
            ),
            array_len as usize,
        );
        let mut array_index: u32 = 0;
        for at_1 in rt::each_in(&raw mut (*this).idx_slice_) {
            let slice = *at_1 as *const ConstantArrayBuilder_ConstantArraySlice;
            // Copy objects from slice into array.
            let mut i: usize = 0;
            while i < ConstantArrayBuilder_ConstantArraySlice::size(slice) {
                let value = DirectHandle_Object::new_Object(ConstantArrayBuilder_Entry::ToHandle_LocalIsolate(
                    ConstantArrayBuilder_ConstantArraySlice::At_const(
                        slice,
                        ConstantArrayBuilder_ConstantArraySlice::start_index(slice).wrapping_add(i),
                    ),
                    isolate,
                ));
                TaggedArrayBase_bb52::set(
                    fixed_array.op_arrow().op_arrow() as *mut TaggedArrayBase_bb52,
                    array_index,
                    value.op_deref(),
                    TaggedArrayBase_bb52::kDefaultMode,
                );
                array_index = array_index.wrapping_add(1);
                i = i.wrapping_add(1);
            }
            // Leave holes where reservations led to unused slots.
            let padding: usize = ConstantArrayBuilder_ConstantArraySlice::capacity(slice)
                .wrapping_sub(ConstantArrayBuilder_ConstantArraySlice::size(slice));
            if array_len.wrapping_sub(array_index) as usize <= padding {
                break;
            }
            array_index = array_index.wrapping_add(padding as u32);
        }
        fixed_array
    }

    pub unsafe fn Insert_Tagged_Smi(this: *mut Self, smi: Tagged_Smi) -> usize {
        let entry = map_Tagged_Smi_u32_a618::find(&raw mut (*this).smi_map_.base, &raw const smi);
        if op_eq___map_iterator_d8a7_ref(entry, map_Tagged_Smi_u32_a618::end(&raw mut (*this).smi_map_.base)) {
            return Self::AllocateReservedEntry(this, smi) as usize;
        }
        (*__map_iterator_d8a7::op_arrow(&raw const entry)).second as usize
    }

    pub unsafe fn Insert(this: *mut Self, number: f64) -> usize {
        if isnan_f64(number) {
            return Self::InsertNaN(this);
        }
        let entry = map_f64_u32_less_f64_d453::find(&raw mut (*this).heap_number_map_.base, &raw const number);
        if op_eq___map_iterator_5295_ref(entry, map_f64_u32_less_f64_d453::end(&raw mut (*this).heap_number_map_.base))
        {
            let index = Self::AllocateIndex(this, ConstantArrayBuilder_Entry::new_f64(number));
            *map_f64_u32_less_f64_d453::op_index(&raw mut (*this).heap_number_map_.base, &raw const number) = index;
            return index as usize;
        }
        (*__map_iterator_5295::op_arrow(&raw const entry)).second as usize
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
            hash_value_const_i8(bigint.c_str()) as u32,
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
            hash_value_const_Scope(scope) as u32,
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
        while i < size_of::<[i8; 3]>() {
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

    pub unsafe fn InsertDeferred(this: *mut Self) -> usize {
        Self::AllocateIndex(this, ConstantArrayBuilder_Entry::Deferred()) as usize
    }

    pub unsafe fn InsertJumpTable(this: *mut Self, size: usize) -> usize {
        Self::AllocateIndexArray(this, ConstantArrayBuilder_Entry::UninitializedJumpTableSmi(), size) as usize
    }

    pub unsafe fn SetDeferredAt(this: *mut Self, index: usize, object: Handle_Object) {
        let slice = Self::IndexToSlice(this, index);
        ConstantArrayBuilder_Entry::SetDeferred(ConstantArrayBuilder_ConstantArraySlice::At(slice, index), object);
    }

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

    pub unsafe fn CreateReservedEntry(this: *mut Self, minimum_operand_size: OperandSize) -> OperandSize {
        let mut i: usize = 0;
        while i < size_of::<[i8; 3]>() {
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
        *map_Tagged_Smi_u32_a618::op_index(&raw mut (*this).smi_map_.base, &raw const value) = index;
        index
    }

    pub unsafe fn CommitReservedEntry(this: *mut Self, operand_size: OperandSize, value: Tagged_Smi) -> usize {
        Self::DiscardReservedEntry(this, operand_size);
        let mut index: usize = 0;
        let entry = map_Tagged_Smi_u32_a618::find(&raw mut (*this).smi_map_.base, &raw const value);
        if op_eq___map_iterator_d8a7_ref(entry, map_Tagged_Smi_u32_a618::end(&raw mut (*this).smi_map_.base)) {
            index = Self::AllocateReservedEntry(this, value) as usize;
        } else {
            let slice = Self::OperandSizeToSlice(this, operand_size);
            index = (*__map_iterator_d8a7::op_arrow(&raw const entry)).second as usize;
            if index > ConstantArrayBuilder_ConstantArraySlice::max_index(slice) {
                // The object is already in the constant array, but may have an
                // index too big for the reserved operand_size. So, duplicate
                // entry with the smaller operand size.
                index = Self::AllocateReservedEntry(this, value) as usize;
            }
        }
        index
    }

    pub unsafe fn DiscardReservedEntry(this: *mut Self, operand_size: OperandSize) {
        ConstantArrayBuilder_ConstantArraySlice::Unreserve(Self::OperandSizeToSlice(this, operand_size));
    }
}

impl ConstantArrayBuilder_Entry {
    pub unsafe fn ToHandle_Isolate(this: *const Self, isolate: *mut Isolate) -> Handle_Object {
        match (*this).tag_ {
            constant_array_builder_entry_tag::kDeferred => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            constant_array_builder_entry_tag::kHandle => return (*this).handle_,
            constant_array_builder_entry_tag::kSmi | constant_array_builder_entry_tag::kJumpTableSmi => {
                return Handle_Object::new_Smi(handle_Smi(*(*this).smi_(), isolate));
            }
            constant_array_builder_entry_tag::kUninitializedJumpTableSmi => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            constant_array_builder_entry_tag::kRawString => {
                return Handle_Object::new_InternalizedString(AstRawString::string(*(*this).raw_string_()));
            }
            constant_array_builder_entry_tag::kConsString => {
                return Handle_Object::new_String_(AstConsString::AllocateFlat_Isolate(
                    *(*this).cons_string_(),
                    isolate,
                ));
            }
            constant_array_builder_entry_tag::kHeapNumber => {
                return Handle_Object::new_Number(FactoryBase_Factory::NewNumber_1(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    *(*this).heap_number_(),
                ));
            }
            constant_array_builder_entry_tag::kBigInt => {
                // This should never fail: the parser will never create a BigInt
                // literal that cannot be allocated.
                return Handle_Object::new_BigInt(
                    BigIntLiteral_Isolate(isolate, (*(*this).bigint_()).c_str()).ToHandleChecked(),
                );
            }
            constant_array_builder_entry_tag::kScope => {
                return Handle_Object::new_ScopeInfo(Scope::scope_info(*(*this).scope_()));
            }
            constant_array_builder_entry_tag::kAsyncIteratorSymbol => {
                return Handle_Object::new_Symbol(FactoryBase_Factory::async_iterator_symbol(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                ));
            }
            constant_array_builder_entry_tag::kClassFieldsSymbol => {
                return Handle_Object::new_Symbol(FactoryBase_Factory::class_fields_symbol(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                ));
            }
            constant_array_builder_entry_tag::kEmptyObjectBoilerplateDescription => {
                return Handle_Object::new_ObjectBoilerplateDescription(
                    FactoryBase_Factory::empty_object_boilerplate_description(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory
                    ),
                );
            }
            constant_array_builder_entry_tag::kEmptyArrayBoilerplateDescription => {
                return Handle_Object::new_ArrayBoilerplateDescription(
                    FactoryBase_Factory::empty_array_boilerplate_description(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory
                    ),
                );
            }
            constant_array_builder_entry_tag::kEmptyFixedArray => {
                return Handle_Object::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                ));
            }
            constant_array_builder_entry_tag::kIteratorSymbol => {
                return Handle_Object::new_Symbol(FactoryBase_Factory::iterator_symbol(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                ));
            }
            constant_array_builder_entry_tag::kInterpreterTrampolineSymbol => {
                return Handle_Object::new_Symbol(FactoryBase_Factory::interpreter_trampoline_symbol(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory));
            }
            constant_array_builder_entry_tag::kNaN => {
                return Handle_Object::new_HeapNumber(FactoryBase_Factory::nan_value(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                ));
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ToHandle_LocalIsolate(this: *const Self, isolate: *mut LocalIsolate) -> Handle_Object {
        match (*this).tag_ {
            constant_array_builder_entry_tag::kDeferred => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            constant_array_builder_entry_tag::kHandle => return (*this).handle_,
            constant_array_builder_entry_tag::kSmi | constant_array_builder_entry_tag::kJumpTableSmi => {
                return Handle_Object::new_Smi(handle_Smi_LocalIsolate_ptr(*(*this).smi_(), isolate));
            }
            constant_array_builder_entry_tag::kUninitializedJumpTableSmi => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            constant_array_builder_entry_tag::kRawString => {
                return Handle_Object::new_InternalizedString(AstRawString::string(*(*this).raw_string_()));
            }
            constant_array_builder_entry_tag::kConsString => {
                return Handle_Object::new_String_(AstConsString::AllocateFlat_LocalIsolate(
                    *(*this).cons_string_(),
                    isolate,
                ));
            }
            constant_array_builder_entry_tag::kHeapNumber => {
                return Handle_Object::new_Number(FactoryBase_LocalFactory::NewNumber_1(
                    LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                    *(*this).heap_number_(),
                ));
            }
            constant_array_builder_entry_tag::kBigInt => {
                // This should never fail: the parser will never create a BigInt
                // literal that cannot be allocated.
                return Handle_Object::new_BigInt(
                    BigIntLiteral_LocalIsolate(isolate, (*(*this).bigint_()).c_str()).ToHandleChecked(),
                );
            }
            constant_array_builder_entry_tag::kScope => {
                return Handle_Object::new_ScopeInfo(Scope::scope_info(*(*this).scope_()));
            }
            constant_array_builder_entry_tag::kAsyncIteratorSymbol => {
                return Handle_Object::new_Symbol(FactoryBase_LocalFactory::async_iterator_symbol(
                    LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                ));
            }
            constant_array_builder_entry_tag::kClassFieldsSymbol => {
                return Handle_Object::new_Symbol(FactoryBase_LocalFactory::class_fields_symbol(LocalIsolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_LocalFactory));
            }
            constant_array_builder_entry_tag::kEmptyObjectBoilerplateDescription => {
                return Handle_Object::new_ObjectBoilerplateDescription(
                    FactoryBase_LocalFactory::empty_object_boilerplate_description(
                        LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory
                    ),
                );
            }
            constant_array_builder_entry_tag::kEmptyArrayBoilerplateDescription => {
                return Handle_Object::new_ArrayBoilerplateDescription(
                    FactoryBase_LocalFactory::empty_array_boilerplate_description(
                        LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory
                    ),
                );
            }
            constant_array_builder_entry_tag::kEmptyFixedArray => {
                return Handle_Object::new_FixedArray(FactoryBase_LocalFactory::empty_fixed_array(
                    LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                ));
            }
            constant_array_builder_entry_tag::kIteratorSymbol => {
                return Handle_Object::new_Symbol(FactoryBase_LocalFactory::iterator_symbol(LocalIsolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_LocalFactory));
            }
            constant_array_builder_entry_tag::kInterpreterTrampolineSymbol => {
                return Handle_Object::new_Symbol(FactoryBase_LocalFactory::interpreter_trampoline_symbol(
                    LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                ));
            }
            constant_array_builder_entry_tag::kNaN => {
                return Handle_Object::new_HeapNumber(FactoryBase_LocalFactory::nan_value(
                    LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                ));
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

// A helper class for constructing constant arrays for the
// interpreter. Each instance of this class is intended to be used to
// generate exactly one FixedArray of constants via the ToFixedArray
// method.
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

    // Capacity of the 8-bit operand slice.
    pub const k8BitCapacity: usize = (1u32 << kBitsPerByte) as usize;
}

pub static ConstantArrayBuilder_k8BitCapacity_: rt::Const<usize> = rt::Const::new(ConstantArrayBuilder::k8BitCapacity);

impl ConstantArrayBuilder {
    // Capacity of the 16-bit operand slice.
    pub const k16BitCapacity: usize = (1u32 << (2 * kBitsPerByte)) as usize - Self::k8BitCapacity;
}

pub static ConstantArrayBuilder_k16BitCapacity_: rt::Const<usize> =
    rt::Const::new(ConstantArrayBuilder::k16BitCapacity);

impl ConstantArrayBuilder {
    // Capacity of the 32-bit operand slice.
    pub const k32BitCapacity: usize = kMaxUInt32 as usize - Self::k16BitCapacity - Self::k8BitCapacity + 1;
}

pub static ConstantArrayBuilder_k32BitCapacity_: rt::Const<usize> =
    rt::Const::new(ConstantArrayBuilder::k32BitCapacity);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilder_Entry {
    pub handle_: Handle_Object,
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
        let mut this = Self { handle_: rt::room!(Handle_Object), tag_: constant_array_builder_entry_tag::kSmi };
        *this.smi_() = smi;
        this
    }

    #[inline]
    pub unsafe fn new_f64(heap_number: f64) -> Self {
        let mut this = Self { handle_: rt::room!(Handle_Object), tag_: constant_array_builder_entry_tag::kHeapNumber };
        *this.heap_number_() = heap_number;
        this
    }

    #[inline]
    pub unsafe fn new_AstRawString_ptr(raw_string: *const AstRawString) -> Self {
        let mut this = Self { handle_: rt::room!(Handle_Object), tag_: constant_array_builder_entry_tag::kRawString };
        *this.raw_string_() = raw_string;
        this
    }

    #[inline]
    pub unsafe fn new_AstConsString_ptr(cons_string: *const AstConsString) -> Self {
        let mut this = Self { handle_: rt::room!(Handle_Object), tag_: constant_array_builder_entry_tag::kConsString };
        *this.cons_string_() = cons_string;
        this
    }

    #[inline]
    pub unsafe fn new_AstBigInt(bigint: AstBigInt) -> Self {
        let mut this = Self { handle_: rt::room!(Handle_Object), tag_: constant_array_builder_entry_tag::kBigInt };
        *this.bigint_() = bigint;
        this
    }

    #[inline]
    pub unsafe fn new_Scope_ptr(scope: *const Scope) -> Self {
        let mut this = Self { handle_: rt::room!(Handle_Object), tag_: constant_array_builder_entry_tag::kScope };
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
    pub unsafe fn SetDeferred(this: *mut Self, handle: Handle_Object) {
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
        Self { handle_: rt::room!(Handle_Object), tag_: tag }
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
    pub constants_: internal_ZoneVector_Entry_22a65,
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
        internal_ZoneVector_Entry_22a65::size(&raw const (*this).constants_)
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
