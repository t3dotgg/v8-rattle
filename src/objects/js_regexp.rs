// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-regexp-inl.h, src/objects/js-regexp.cc, src/objects/js-regexp.h

use crate::builtin_definitions::builtin;
use crate::include::v8_maybe::{kNullMaybe, v8_Nothing_135_f3b17};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::{__Cr_get_T_616_631ff, __Cr_get_T_616_81f49, pair};
use crate::lib::array::__Cr_array_b7f31;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::bit_field::{
    BitField_bool_0_1, BitField_bool_1_1, BitField_bool_2_1, BitField_bool_3_1, BitField_bool_4_1, BitField_bool_5_1,
    BitField_bool_6_1, BitField_bool_7_1, BitField_bool_8_1, base_kShift_185f4, base_kShift_41d33,
};
use crate::src::base::flags::{Flags, base_op_and_T_T_10d27, base_op_and_T_T_26ac5, base_op_or_T_T_bc933};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::memory::base_ReadUnalignedValue_usize_28_77a81;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::builtins::builtins::Builtins;
use crate::src::common::globals::{AllocationHint, allocation_type, kTaggedSize, new_js_object_type, store_origin};
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, DirectHandle_JSPrototype, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, kNullMaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::{
    Cast_Smi_Object_Tagged, TrustedCast, UncheckedCast_543, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_Object_SourceLocation_520_19179,
    internal_TrustedCast_T_SourceLocation_390_5e17d,
};
use crate::src::objects::code::Code;
use crate::src::objects::dictionary::{BaseNameDictionary, Dictionary, NameDictionary, NameDictionaryShape};
use crate::src::objects::elements_kind::PACKED_SMI_ELEMENTS;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, TaggedArrayBase_bb52, TrustedFixedArray, kDefaultMode};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_object::{AllocationWitness, HeapObject, IsJSFunction};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::{JSFunction, JSFunctionWithPrototype};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::Null;
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::property_details::{PropertyDetails, property_cell_type};
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{FlatStringReader, InternalizedString, String_};
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::{
    SmiBitFieldMember, TaggedField, TaggedMember, TaggedMember_7b52, TaggedMember_TrustedByteArray_f465,
};
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::union::JSAny;
use crate::src::regexp::regexp::RegExp;
use crate::src::regexp::regexp_flags::{TryFlagFromChar, flag};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer::TrustedPointerMember;
use crate::src::sandbox::trusted_pointer_tag::kRegExpDataTrustedPointerTag;

impl JSRegExp {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn last_index(this: *const Self) -> Tagged_Object {
        <TaggedField<Object, 20>>::internal_load_Tagged_HeapObject_i32_bd42d::<20>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            0,
        )
    }

    #[inline]
    pub unsafe fn set_last_index(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        <TaggedField<Object, 20>>::store_Tagged_Object::<20>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_Object_CompressedMaybeObjectSlot(
            &raw mut (*this).base.base.base,
            HeapObject::RawMaybeWeakField(&raw const (*this).base.base.base, Self::kLastIndexOffset),
            value,
            mode,
        );
    }

    /// Instance fields accessors.
    /// Returns the escaped source as specced by
    /// https://tc39.es/ecma262/#sec-escaperegexppattern.
    #[inline]
    pub unsafe fn source(this: *const Self, isolate: IsolateForSandbox) -> internal_Tagged_c3d49<String_> {
        RegExpData::escaped_source(Self::data(this, isolate).op_arrow())
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> Flags<u32> {
        let smi = Cast_Smi_Object_Tagged((*this).flags_.internal_load_const_8fdac(), SourceLocation::CurrentIfDebug());
        <Flags<u32>>::base_new_T_8f479(smi.value() as u32)
    }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_Tagged_Object(
            &raw mut (*this).flags_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn data(this: *const Self, isolate: IsolateForSandbox) -> internal_Tagged_c3d49<RegExpData> {
        TrustedPointerMember::<RegExpData>::internal_load_IsolateForSandbox_const_10bbf::<
            { kRegExpDataTrustedPointerTag },
        >(&raw const (*this).data_, isolate)
    }

    #[inline]
    pub unsafe fn set_data(this: *mut Self, value: internal_Tagged_c3d49<RegExpData>, mode: WriteBarrierMode) {
        TrustedPointerMember::<RegExpData>::internal_store_HeapObject_ptr_T_WriteBarrierMode_9fe3b::<
            { kRegExpDataTrustedPointerTag },
        >(&raw mut (*this).data_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn has_data(this: *const Self) -> bool {
        !TrustedPointerMember::<RegExpData>::is_empty(&raw const (*this).data_)
    }

    #[inline]
    pub unsafe fn clear_data(this: *mut Self) {
        TrustedPointerMember::<RegExpData>::clear(&raw mut (*this).data_, &raw mut (*this).base.base.base);
    }

    #[inline]
    pub unsafe fn FlagsToString(flags: Flags<u32>, out_buffer: *mut __Cr_array_b7f31<i8, 10>) -> *const i8 {
        let mut cursor: i32 = 0;
        let buffer = out_buffer;
        if base_op_and_T_T_26ac5(flags, Self::kHasIndices).to_u32() != 0 {
            let v_1 = cursor;
            cursor = v_1.wrapping_add(1);
            *__Cr_array_b7f31::<i8, 10>::op_index(buffer, v_1 as usize) = b'd' as i8;
        }
        if base_op_and_T_T_26ac5(flags, Self::kGlobal).to_u32() != 0 {
            let v_2 = cursor;
            cursor = v_2.wrapping_add(1);
            *__Cr_array_b7f31::<i8, 10>::op_index(buffer, v_2 as usize) = b'g' as i8;
        }
        if base_op_and_T_T_26ac5(flags, Self::kIgnoreCase).to_u32() != 0 {
            let v_3 = cursor;
            cursor = v_3.wrapping_add(1);
            *__Cr_array_b7f31::<i8, 10>::op_index(buffer, v_3 as usize) = b'i' as i8;
        }
        if base_op_and_T_T_26ac5(flags, Self::kLinear).to_u32() != 0 {
            let v_4 = cursor;
            cursor = v_4.wrapping_add(1);
            *__Cr_array_b7f31::<i8, 10>::op_index(buffer, v_4 as usize) = b'l' as i8;
        }
        if base_op_and_T_T_26ac5(flags, Self::kMultiline).to_u32() != 0 {
            let v_5 = cursor;
            cursor = v_5.wrapping_add(1);
            *__Cr_array_b7f31::<i8, 10>::op_index(buffer, v_5 as usize) = b'm' as i8;
        }
        if base_op_and_T_T_26ac5(flags, Self::kDotAll).to_u32() != 0 {
            let v_6 = cursor;
            cursor = v_6.wrapping_add(1);
            *__Cr_array_b7f31::<i8, 10>::op_index(buffer, v_6 as usize) = b's' as i8;
        }
        if base_op_and_T_T_26ac5(flags, Self::kUnicode).to_u32() != 0 {
            let v_7 = cursor;
            cursor = v_7.wrapping_add(1);
            *__Cr_array_b7f31::<i8, 10>::op_index(buffer, v_7 as usize) = b'u' as i8;
        }
        if base_op_and_T_T_26ac5(flags, Self::kUnicodeSets).to_u32() != 0 {
            let v_8 = cursor;
            cursor = v_8.wrapping_add(1);
            *__Cr_array_b7f31::<i8, 10>::op_index(buffer, v_8 as usize) = b'v' as i8;
        }
        if base_op_and_T_T_26ac5(flags, Self::kSticky).to_u32() != 0 {
            let v_9 = cursor;
            cursor = v_9.wrapping_add(1);
            *__Cr_array_b7f31::<i8, 10>::op_index(buffer, v_9 as usize) = b'y' as i8;
        }
        let v_10 = cursor;
        cursor = v_10.wrapping_add(1);
        *__Cr_array_b7f31::<i8, 10>::op_index(buffer, v_10 as usize) = 0;
        __Cr_array_b7f31::<i8, 10>::data(buffer)
    }
}

impl RegExpData {
    #[inline]
    pub unsafe fn type_tag(this: *const Self) -> RegExpData_Type {
        (*this).type_tag_.internal_load_const_f32e3().value() as RegExpData_Type
    }

    #[inline]
    pub unsafe fn set_type_tag(this: *mut Self, type_: RegExpData_Type) {
        <TaggedMember<Smi>>::store_Tagged_Smi(
            &raw mut (*this).type_tag_,
            this as *mut HeapObject,
            Smi::internal_FromEnum_T_92_1a48d(type_),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn original_source(this: *const Self) -> internal_Tagged_c3d49<String_> {
        (*this).original_source_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_original_source(this: *mut Self, value: internal_Tagged_c3d49<String_>, mode: WriteBarrierMode) {
        <TaggedMember<String_>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).original_source_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn escaped_source(this: *const Self) -> internal_Tagged_c3d49<String_> {
        (*this).escaped_source_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_escaped_source(this: *mut Self, value: internal_Tagged_c3d49<String_>, mode: WriteBarrierMode) {
        <TaggedMember<String_>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).escaped_source_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> Flags<u32> {
        <Flags<u32>>::base_new_T_8f479((*this).flags_.internal_load_const_f32e3().value() as u32)
    }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, flags: Flags<u32>) {
        <TaggedMember<Smi>>::store_Tagged_Smi(
            &raw mut (*this).flags_,
            this as *mut HeapObject,
            Smi::FromInt(flags.to_u32() as i32),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn wrapper(this: *const Self) -> internal_Tagged_c3d49<RegExpDataWrapper> {
        (*this).wrapper_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_wrapper(
        this: *mut Self,
        value: internal_Tagged_c3d49<RegExpDataWrapper>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<RegExpDataWrapper>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).wrapper_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn quick_check_mask(this: *const Self) -> u32 { (*this).quick_check_mask_ }

    #[inline]
    pub unsafe fn set_quick_check_mask(this: *mut Self, value: u32) { (*this).quick_check_mask_ = value; }

    #[inline]
    pub unsafe fn quick_check_value(this: *const Self) -> u32 { (*this).quick_check_value_ }

    #[inline]
    pub unsafe fn set_quick_check_value(this: *mut Self, value: u32) { (*this).quick_check_value_ = value; }

    #[inline]
    pub unsafe fn set_quick_check_reject_bitset_word(this: *mut Self, index: i32, value: u32) {
        *(&raw mut (*this).quick_check_reject_bitset_ as *mut u32).offset(index as isize) = value;
    }

    #[inline]
    pub unsafe fn internal_flags(this: *const Self) -> u32 { (*this).internal_flags_ }

    #[inline]
    pub unsafe fn set_internal_flags(this: *mut Self, value: u32) { (*this).internal_flags_ = value; }

    #[inline]
    pub unsafe fn clear_quick_check(this: *mut Self) {
        (*this).quick_check_mask_ = 0;
        (*this).quick_check_value_ = 0;
        for i in 0..Self::kQuickCheckBitsetWords {
            *(&raw mut (*this).quick_check_reject_bitset_ as *mut u32).offset(i as isize) = 0;
        }
        // kHasQuickCheck is the only internal flag, so this clears the quick check
        // too.  The padding just tags along, since it sits in the same tail and is
        // otherwise never written.
        (*this).internal_flags_ = 0;
    }

    #[inline]
    pub unsafe fn capture_count(this: *const Self) -> i32 {
        match Self::type_tag(this) {
            reg_exp_data_type::ATOM => return 0,
            reg_exp_data_type::EXPERIMENTAL | reg_exp_data_type::IRREGEXP => {
                return IrRegExpData::capture_count(UncheckedCast_543::<Self, IrRegExpData>(this).op_arrow());
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl RegExpDataWrapper {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).regexp_data_wrapper_map());
        (*this).data_ = TrustedPointerMember::<RegExpData>::new();
    }

    #[inline]
    pub unsafe fn data(this: *const Self, isolate: IsolateForSandbox) -> internal_Tagged_c3d49<RegExpData> {
        TrustedPointerMember::<RegExpData>::internal_load_IsolateForSandbox_const_10bbf::<
            { kRegExpDataTrustedPointerTag },
        >(&raw const (*this).data_, isolate)
    }

    #[inline]
    pub unsafe fn set_data(this: *mut Self, value: internal_Tagged_c3d49<RegExpData>, mode: WriteBarrierMode) {
        TrustedPointerMember::<RegExpData>::internal_store_HeapObject_ptr_T_WriteBarrierMode_9fe3b::<
            { kRegExpDataTrustedPointerTag },
        >(&raw mut (*this).data_, &raw mut (*this).base.base, value, mode);
    }
}

impl AtomRegExpData {
    #[inline]
    pub unsafe fn pattern(this: *const Self) -> internal_Tagged_c3d49<String_> {
        (*this).pattern_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_pattern(this: *mut Self, value: internal_Tagged_c3d49<String_>, mode: WriteBarrierMode) {
        <TaggedMember<String_>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).pattern_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }
}

impl IrRegExpData {
    #[inline]
    pub unsafe fn latin1_code(this: *const Self, isolate: IsolateForSandbox) -> internal_Tagged_c3d49<Code> {
        TrustedPointerMember::<Code>::internal_load_IsolateForSandbox_const_69df5::<13>(
            &raw const (*this).latin1_code_,
            isolate,
        )
    }

    #[inline]
    pub unsafe fn set_latin1_code(this: *mut Self, value: internal_Tagged_c3d49<Code>, mode: WriteBarrierMode) {
        TrustedPointerMember::<Code>::internal_store_HeapObject_ptr_T_WriteBarrierMode_7faff::<13>(
            &raw mut (*this).latin1_code_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_latin1_code(this: *const Self) -> bool {
        !TrustedPointerMember::<Code>::is_empty(&raw const (*this).latin1_code_)
    }

    #[inline]
    pub unsafe fn clear_latin1_code(this: *mut Self) {
        TrustedPointerMember::<Code>::clear(&raw mut (*this).latin1_code_, this as *mut HeapObject);
    }

    #[inline]
    pub unsafe fn uc16_code(this: *const Self, isolate: IsolateForSandbox) -> internal_Tagged_c3d49<Code> {
        TrustedPointerMember::<Code>::internal_load_IsolateForSandbox_const_69df5::<13>(
            &raw const (*this).uc16_code_,
            isolate,
        )
    }

    #[inline]
    pub unsafe fn set_uc16_code(this: *mut Self, value: internal_Tagged_c3d49<Code>, mode: WriteBarrierMode) {
        TrustedPointerMember::<Code>::internal_store_HeapObject_ptr_T_WriteBarrierMode_7faff::<13>(
            &raw mut (*this).uc16_code_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_uc16_code(this: *const Self) -> bool {
        !TrustedPointerMember::<Code>::is_empty(&raw const (*this).uc16_code_)
    }

    #[inline]
    pub unsafe fn clear_uc16_code(this: *mut Self) {
        TrustedPointerMember::<Code>::clear(&raw mut (*this).uc16_code_, this as *mut HeapObject);
    }

    #[inline]
    pub unsafe fn has_code(this: *const Self, is_one_byte: bool) -> bool {
        if is_one_byte { Self::has_latin1_code(this) } else { Self::has_uc16_code(this) }
    }

    #[inline]
    pub unsafe fn set_code(this: *mut Self, is_one_byte: bool, code: internal_Tagged_c3d49<Code>) {
        if is_one_byte {
            Self::set_latin1_code(this, code, UPDATE_WRITE_BARRIER);
        } else {
            Self::set_uc16_code(this, code, UPDATE_WRITE_BARRIER);
        }
    }

    #[inline]
    pub unsafe fn code(
        this: *const Self,
        isolate: IsolateForSandbox,
        is_one_byte: bool,
    ) -> internal_Tagged_c3d49<Code> {
        if is_one_byte { Self::latin1_code(this, isolate) } else { Self::uc16_code(this, isolate) }
    }

    #[inline]
    pub unsafe fn latin1_bytecode(this: *const Self) -> internal_Tagged_c3d49<TrustedByteArray> {
        (*this).latin1_bytecode_.internal_load_const_c9841()
    }

    #[inline]
    pub unsafe fn set_latin1_bytecode(
        this: *mut Self,
        value: internal_Tagged_c3d49<TrustedByteArray>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_TrustedByteArray_f465::internal_store_HeapObject_ptr_T_WriteBarrierMode_ee807(
            &raw mut (*this).latin1_bytecode_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_latin1_bytecode(this: *const Self) -> bool {
        !(*this).latin1_bytecode_.internal_load_const_c9841().base.is_null()
    }

    #[inline]
    pub unsafe fn clear_latin1_bytecode(this: *mut Self) {
        TaggedMember_TrustedByteArray_f465::internal_store_HeapObject_ptr_T_WriteBarrierMode_ee807(
            &raw mut (*this).latin1_bytecode_,
            this as *mut HeapObject,
            <internal_Tagged_c3d49<TrustedByteArray>>::new(),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn uc16_bytecode(this: *const Self) -> internal_Tagged_c3d49<TrustedByteArray> {
        (*this).uc16_bytecode_.internal_load_const_c9841()
    }

    #[inline]
    pub unsafe fn set_uc16_bytecode(
        this: *mut Self,
        value: internal_Tagged_c3d49<TrustedByteArray>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_TrustedByteArray_f465::internal_store_HeapObject_ptr_T_WriteBarrierMode_ee807(
            &raw mut (*this).uc16_bytecode_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_uc16_bytecode(this: *const Self) -> bool {
        !(*this).uc16_bytecode_.internal_load_const_c9841().base.is_null()
    }

    #[inline]
    pub unsafe fn clear_uc16_bytecode(this: *mut Self) {
        TaggedMember_TrustedByteArray_f465::internal_store_HeapObject_ptr_T_WriteBarrierMode_ee807(
            &raw mut (*this).uc16_bytecode_,
            this as *mut HeapObject,
            <internal_Tagged_c3d49<TrustedByteArray>>::new(),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn capture_name_map(this: *const Self) -> internal_Tagged_c3d49<TrustedFixedArray> {
        (*this).capture_name_map_.internal_load_const_c9841()
    }

    #[inline]
    pub unsafe fn set_capture_name_map_Tagged_TrustedFixedArray(
        this: *mut Self,
        value: internal_Tagged_c3d49<TrustedFixedArray>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_7b52::internal_store_HeapObject_ptr_T_WriteBarrierMode_ee807(
            &raw mut (*this).capture_name_map_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_capture_name_map(this: *mut Self, value: DirectHandle<TrustedFixedArray>) {
        if value.is_null() {
            Self::clear_capture_name_map(this);
        } else {
            Self::set_capture_name_map_Tagged_TrustedFixedArray(
                this,
                value.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
        }
    }

    #[inline]
    pub unsafe fn has_capture_name_map(this: *const Self) -> bool {
        !(*this).capture_name_map_.internal_load_const_c9841().base.is_null()
    }

    #[inline]
    pub unsafe fn clear_capture_name_map(this: *mut Self) {
        TaggedMember_7b52::internal_store_HeapObject_ptr_T_WriteBarrierMode_ee807(
            &raw mut (*this).capture_name_map_,
            this as *mut HeapObject,
            <internal_Tagged_c3d49<TrustedFixedArray>>::new(),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn has_bytecode(this: *const Self, is_one_byte: bool) -> bool {
        if is_one_byte { Self::has_latin1_bytecode(this) } else { Self::has_uc16_bytecode(this) }
    }

    #[inline]
    pub unsafe fn clear_bytecode(this: *mut Self, is_one_byte: bool) {
        if is_one_byte {
            Self::clear_latin1_bytecode(this);
        } else {
            Self::clear_uc16_bytecode(this);
        }
    }

    #[inline]
    pub unsafe fn set_bytecode(this: *mut Self, is_one_byte: bool, bytecode: internal_Tagged_c3d49<TrustedByteArray>) {
        if is_one_byte {
            Self::set_latin1_bytecode(this, bytecode, UPDATE_WRITE_BARRIER);
        } else {
            Self::set_uc16_bytecode(this, bytecode, UPDATE_WRITE_BARRIER);
        }
    }

    #[inline]
    pub unsafe fn bytecode(this: *const Self, is_one_byte: bool) -> internal_Tagged_c3d49<TrustedByteArray> {
        if is_one_byte { Self::latin1_bytecode(this) } else { Self::uc16_bytecode(this) }
    }

    #[inline]
    pub unsafe fn max_register_count(this: *const Self) -> i32 {
        (*this).max_register_count_.internal_load_const_f32e3().value()
    }

    #[inline]
    pub unsafe fn set_max_register_count(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_Tagged_Smi(
            &raw mut (*this).max_register_count_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// Number of captures (without the match itself).
    #[inline]
    pub unsafe fn capture_count(this: *const Self) -> i32 { (*this).capture_count_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn set_capture_count(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_Tagged_Smi(
            &raw mut (*this).capture_count_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn ticks_until_tier_up(this: *const Self) -> i32 {
        (*this).ticks_until_tier_up_.internal_load_const_f32e3().value()
    }

    #[inline]
    pub unsafe fn set_ticks_until_tier_up(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_Tagged_Smi(
            &raw mut (*this).ticks_until_tier_up_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn backtrack_limit(this: *const Self) -> i32 {
        (*this).backtrack_limit_.internal_load_const_f32e3().value()
    }

    #[inline]
    pub unsafe fn set_backtrack_limit(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_Tagged_Smi(
            &raw mut (*this).backtrack_limit_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn bit_field(this: *const Self) -> IrRegExpData_Bits { (*this).bit_field_.internal_load_const_ce3f3() }

    #[inline]
    pub unsafe fn set_bit_field(this: *mut Self, value: IrRegExpData_Bits) {
        SmiBitFieldMember::<IrRegExpData_Bits>::store(&raw mut (*this).bit_field_, value);
    }

    #[inline]
    pub unsafe fn can_be_zero_length(this: *const Self) -> bool {
        Self::bit_field(this).base.internal_get_const_64_fa84f::<0, { BitField_bool_0_1::base_kMask_7f9bd }>()
    }

    #[inline]
    pub unsafe fn set_can_be_zero_length(this: *mut Self, value: bool) {
        Self::set_bit_field(
            this,
            Self::bit_field(this)
                .base
                .internal_with_bool_const_70_a0e89::<0, { BitField_bool_0_1::base_kMask_7f9bd }, { base_kShift_185f4 }>(
                    value,
                ),
        );
    }

    #[inline]
    pub unsafe fn is_linear_executable(this: *const Self) -> bool {
        Self::bit_field(this).base.internal_get_const_64_fa84f::<1, { BitField_bool_1_1::base_kMask_abb4b }>()
    }
}

impl JSRegExpResultIndices {
    pub unsafe fn BuildIndices(
        isolate: *mut Isolate,
        match_info: DirectHandle<RegExpMatchInfo>,
        re_data: DirectHandle<RegExpData>,
    ) -> DirectHandle<Self> {
        let indices =
            DirectHandle::<Self>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<JSObject, Self>(
                Factory::NewJSObjectFromMap(
                    Isolate::factory(isolate),
                    DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::regexp_result_indices_map(isolate)),
                    allocation_type::kYoung,
                    MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                    new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                ),
                SourceLocation::CurrentIfDebug(),
            ));
        // Initialize indices length to avoid having a partially initialized object
        // should GC be triggered by creating a NewFixedArray.
        JSArray::set_length(indices.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSArray, Smi::zero());
        // Build indices array from RegExpMatchInfo.
        let num_indices = RegExpMatchInfo::number_of_capture_registers(
            match_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        );
        let num_results = num_indices >> 1;
        let indices_array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                num_results as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        JSArray::SetContent(
            isolate,
            DirectHandle::<JSArray>::new_T_669::<Self>(indices),
            DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(indices_array),
        );
        for i in 0..num_results {
            let start_offset = RegExpMatchInfo::capture(
                match_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                RegExpMatchInfo::capture_start_index(i),
            );
            let end_offset = RegExpMatchInfo::capture(
                match_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                RegExpMatchInfo::capture_end_index(i),
            );
            // Any unmatched captures are set to undefined, otherwise we set them to a
            // subarray of the indices.
            if start_offset == -1 {
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    indices_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    i as u32,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
                    ),
                    kDefaultMode,
                );
            } else {
                let indices_sub_array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                    FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        2,
                        allocation_type::kYoung,
                        AllocationHint::new(),
                    ),
                );
                <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                    indices_sub_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    0,
                    Smi::FromInt(start_offset),
                );
                <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                    indices_sub_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    1,
                    Smi::FromInt(end_offset),
                );
                let indices_sub_jsarray =
                    DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArrayWithElements_u32(
                        Isolate::factory(isolate),
                        DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(indices_sub_array),
                        PACKED_SMI_ELEMENTS,
                        2,
                        allocation_type::kYoung,
                    ));
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    indices_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    i as u32,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        indices_sub_jsarray.internal_op_deref_const_6bcd5().base.base,
                    ),
                    kDefaultMode,
                );
            }
        }
        // If there are no capture groups, set the groups property to undefined.
        let groups_index = FieldIndex::ForDescriptor(
            HeapObject::map(indices.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            InternalIndex::new(Self::kGroupsDescriptorIndex as usize),
        );
        if RegExpData::type_tag(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            != reg_exp_data_type::IRREGEXP
            || !IrRegExpData::has_capture_name_map(
                internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, IrRegExpData>(
                    re_data,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            )
        {
            JSObject::FastPropertyAtPut(
                indices.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSObject,
                groups_index,
                Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
                ),
                UPDATE_WRITE_BARRIER,
            );
            return indices;
        }
        // Create a groups property which returns a dictionary of named captures to
        // their corresponding capture indices.
        let names = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<TrustedFixedArray>(
            IrRegExpData::capture_name_map(
                internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, IrRegExpData>(
                    re_data,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            ),
            isolate,
        );
        let num_names = (*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
            names.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TrustedFixedArrayBase,
        )) >> 1) as i32;
        let group_names = DirectHandle::<HeapObject>::new_T_669::<NameDictionary>(Factory::NewNameDictionary(
            Isolate::factory(isolate),
            num_names,
        ));
        let mut group_names_dict = internal_Cast_T_SourceLocation_520_cef79::<HeapObject, NameDictionary>(
            group_names,
            SourceLocation::CurrentIfDebug(),
        );
        for i in 0..num_names {
            let base_offset = i.wrapping_mul(2);
            let name_offset = base_offset;
            let index_offset = base_offset.wrapping_add(1);
            let name = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                    TaggedArrayBase_bb52::internal_get_u32_const_83419(
                        names.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_bb52,
                        name_offset as u32,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let smi_index = Cast_Smi_Object_Tagged(
                TaggedArrayBase_bb52::internal_get_u32_const_83419(
                    names.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_bb52,
                    index_offset as u32,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            let mut capture_indices = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    indices_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    smi_index.value() as u32,
                ),
                isolate,
            );
            if !IsUndefined(capture_indices.internal_op_deref_const_1a7e3()) {
                capture_indices =
                    DirectHandle::<Object>::new_T_669::<JSArray>(internal_Cast_T_SourceLocation_520_cef79::<
                        Object,
                        JSArray,
                    >(
                        capture_indices, SourceLocation::CurrentIfDebug()
                    ));
            }
            let group_entry = HashTable::<NameDictionary, NameDictionaryShape>::FindEntry_DirectHandle_Name::<
                { NameDictionaryShape::kMatchNeedsHoleCheck },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(
                group_names_dict.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut HashTable<NameDictionary, NameDictionaryShape>,
                isolate,
                DirectHandle::<Name>::new_T_669::<String_>(name),
            );
            // Duplicate group entries are possible if the capture groups are in
            // different alternatives, i.e. only one of them can actually match.
            // Therefore when we find a duplicate entry, either the current entry is
            // undefined (didn't match anything) or the indices for the current capture
            // are undefined. In the latter case we don't do anything, in the former
            // case we update the entry.
            if group_entry.is_found() {
                if !IsUndefined(capture_indices.internal_op_deref_const_1a7e3()) {
                    Dictionary::<NameDictionary, NameDictionaryShape>::ValueAtPut::<
                        { NameDictionary::kEntryValueIndex },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                    >(
                        group_names_dict.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                        group_entry,
                        capture_indices.internal_op_deref_const_1a7e3(),
                        UPDATE_WRITE_BARRIER,
                    );
                }
            } else {
                group_names_dict = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::Add_DirectHandle(
                    isolate,
                    group_names_dict,
                    DirectHandle::<Name>::new_T_669::<String_>(name),
                    capture_indices,
                    PropertyDetails::Empty(property_cell_type::kNoCell),
                    std::ptr::null_mut::<InternalIndex>(),
                )
                .ToHandleChecked();
            }
        }
        // Convert group_names to a JSObject and store at the groups property of the
        // result indices.
        let elements = DirectHandle::<FixedArrayBase>::internal_new_T_674_84c5b::<FixedArray>(
            FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        let null = DirectHandle::<Null>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_null_value_df4cf(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        let js_group_names = Factory::NewSlowJSObjectWithPropertiesAndElements(
            Isolate::factory(isolate),
            DirectHandle_JSPrototype::new_T_669::<Null>(null),
            group_names,
            elements,
        );
        JSObject::FastPropertyAtPut(
            indices.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSObject,
            groups_index,
            Tagged_Object::new_TaggedImpl_1_usize(js_group_names.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        indices
    }
}

impl JSRegExp {
    pub unsafe fn FlagsFromString(
        isolate: *mut Isolate,
        flags: DirectHandle<String_>,
    ) -> __Cr_optional_15d95<Flags<u32>> {
        let length = String_::length(flags.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32;
        // A longer flags string cannot be valid.
        if length > Self::kFlagCount {
            return __Cr_optional_15d95::<Flags<u32>>::__Cr_new_0c043();
        }
        let mut value = <Flags<i32>>::base_new_c6769();
        rt::local!(reader, FlatStringReader);
        FlatStringReader::ctor(
            reader,
            isolate,
            String_::Flatten_String__DirectHandle(isolate, flags, allocation_type::kYoung),
        );
        let _reader = rt::guard(reader);
        for i in 0..length {
            let mut flag = Self::FlagFromChar(FlatStringReader::Get(reader, i as u32) as i8);
            if !flag.base.base.base.base.base.__Cr_has_value_const_bef97() {
                return __Cr_optional_15d95::<Flags<u32>>::__Cr_new_0c043();
            }
            if base_op_and_T_T_10d27(value, *__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut flag)).to_i32() != 0
            {
                // Duplicate.
                return __Cr_optional_15d95::<Flags<u32>>::__Cr_new_0c043();
            }
            <Flags<i32>>::base_op_or_assign_T_4c4fb(
                &raw mut value,
                *__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut flag),
            );
        }
        __Cr_optional_15d95::<Flags<u32>>::__Cr_new_T_389_124fd(Self::AsJSRegExpFlags(value))
    }

    pub unsafe fn StringFromFlags(isolate: *mut Isolate, flags: Flags<u32>) -> DirectHandle<String_> {
        rt::local!(buffer, __Cr_array_b7f31<i8, 10>);
        DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                Self::FlagsToString(flags, buffer),
                allocation_type::kYoung,
            ),
        )
    }

    pub unsafe fn New(
        isolate: *mut Isolate,
        original_source: DirectHandle<String_>,
        flags: Flags<u32>,
        backtrack_limit: u32,
    ) -> MaybeDirectHandle<Self> {
        let constructor = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::regexp_function(isolate));
        let regexp =
            DirectHandle::<Self>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<JSObject, Self>(
                Factory::NewJSObject(
                    Isolate::factory(isolate),
                    constructor,
                    allocation_type::kYoung,
                    new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                ),
                SourceLocation::CurrentIfDebug(),
            ));
        // Clear the data field, as a GC can be triggered before the field is set
        // during compilation.
        Self::clear_data(regexp.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        Self::Initialize_Flags_Flag_u32(isolate, regexp, original_source, flags, backtrack_limit)
    }

    pub unsafe fn Initialize(
        isolate: *mut Isolate,
        regexp: DirectHandle<Self>,
        original_source: DirectHandle<String_>,
        flags_string: DirectHandle<String_>,
    ) -> MaybeDirectHandle<Self> {
        let mut flags = Self::FlagsFromString(isolate, flags_string);
        if !flags.base.base.base.base.base.__Cr_has_value_const_bef97()
            || !RegExp::VerifyFlags(Self::AsRegExpFlags(*__Cr_optional_15d95::<Flags<u32>>::__Cr_value_f7c19(
                &raw mut flags,
            )))
        {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewSyntaxError_DirectHandle_String_(
                        Isolate::factory(isolate),
                        message_template::kInvalidRegExpFlags,
                        flags_string,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        Self::Initialize_Flags_Flag_u32(
            isolate,
            regexp,
            original_source,
            *__Cr_optional_15d95::<Flags<u32>>::__Cr_value_f7c19(&raw mut flags),
            Self::kNoBacktrackLimit,
        )
    }

    pub unsafe fn Initialize_Flags_Flag_u32(
        isolate: *mut Isolate,
        regexp: DirectHandle<Self>,
        mut original_source: DirectHandle<String_>,
        flags: Flags<u32>,
        backtrack_limit: u32,
    ) -> MaybeDirectHandle<Self> {
        let factory = Isolate::factory(isolate);
        // If source is the empty string we set it to "(?:)" instead as
        // suggested by ECMA-262, 5th, section 15.10.4.1.
        if String_::length(original_source.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == 0 {
            original_source = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_query_colon_string_97e00(factory as *mut FactoryBase<Factory>),
            );
        }
        original_source = String_::Flatten_String__DirectHandle(isolate, original_source, allocation_type::kYoung);
        if RegExp::Compile(isolate, regexp, original_source, Self::AsRegExpFlags(flags), backtrack_limit).IsEmpty() {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        Self::set_flags(
            regexp.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(flags.to_u32() as i32).base),
            UPDATE_WRITE_BARRIER,
        );
        let map = HeapObject::map(regexp.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        let constructor = Map::GetConstructor(map.op_arrow());
        if IsJSFunction(constructor)
            && JSFunction::initial_map(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                    constructor,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
            .base
            .base
            .op_eq::<1>(map.base.base)
        {
            // If we still have the original map, set in-object properties directly.
            JSObject::InObjectPropertyPutAtOffset(
                regexp.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSObject,
                Self::kLastIndexOffset,
                Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(Self::kInitialLastIndexValue).base),
                SKIP_WRITE_BARRIER,
            );
        } else {
            // Map has changed, so use generic, but slower, method.
            if Object::SetProperty_Isolate_ptr(
                isolate,
                DirectHandle::<JSAny>::new_T_669::<Self>(regexp),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_lastIndex_string_c2485(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::new_T_669::<Smi>(DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(
                    Smi::FromInt(Self::kInitialLastIndexValue),
                    isolate,
                )),
                store_origin::kMaybeKeyed,
                v8_Nothing_135_f3b17(),
            )
            .IsEmpty()
            {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        MaybeDirectHandle::<Self>::new_T_259::<Self>(regexp)
    }
}

impl RegExpData {
    pub unsafe fn HasCompiledCode(this: *const Self) -> bool {
        if Self::type_tag(this) != reg_exp_data_type::IRREGEXP {
            return false;
        }
        let re_data = TrustedCast::<Self, IrRegExpData>(this);
        IrRegExpData::has_latin1_code(re_data.op_arrow()) || IrRegExpData::has_uc16_code(re_data.op_arrow())
    }

    /// True iff the quick-check filters prove that no match can begin at
    /// |subject[index]|.  |subject| must be one-byte and flat.  Mirrored by
    /// RegExpExecInternal in builtins-regexp-gen.cc; keep the two in sync.
    pub unsafe fn QuickCheckRejects(this: *const Self, subject: base_Vector_d161b<u8>, index: i32) -> bool {
        if (Self::internal_flags(this) & Self::kHasQuickCheck) == 0 {
            return false;
        }
        let remaining = subject.length().wrapping_sub(index);
        // The mask compares four characters at once, so it needs four to be left.
        // Near the end of the subject we skip it and fall through to the bitset,
        // which only ever looks at one.
        if Self::quick_check_mask(this) != 0 && remaining >= size_of::<u32>() as i32 {
            let chars = base_ReadUnalignedValue_usize_28_77a81::<u32>(subject.begin().offset(index as isize) as usize);
            if (chars & Self::quick_check_mask(this)) != Self::quick_check_value(this) {
                return true;
            }
        }
        // A set bit means "no match can start with this character", so an all-zero
        // bitset rejects nothing and costs us only the test.  There is nothing to
        // look at only once the position is past the last character.
        if remaining == 0 {
            return false;
        }
        let parts = Self::QuickCheckBitsetBit(*subject.op_index(index as usize));
        let word = __Cr_get_T_616_81f49::<i32, u32>(&raw const parts);
        let bit = __Cr_get_T_616_631ff::<i32, u32>(&raw const parts);
        (*(&raw const (*this).quick_check_reject_bitset_ as *const u32).offset(*word as isize) & *bit) != 0
    }
}

impl IrRegExpData {
    /// Only irregexps are subject to tier-up.
    pub unsafe fn CanTierUp(this: *mut Self) -> bool {
        (*v8_flags.p()).regexp_tier_up.to_bool()
            && RegExpData::type_tag(this as *const RegExpData) == reg_exp_data_type::IRREGEXP
    }

    /// An irregexp is considered to be marked for tier up if the tier-up ticks
    /// value reaches zero.
    pub unsafe fn MarkedForTierUp(this: *mut Self) -> bool {
        if !Self::CanTierUp(this) {
            return false;
        }
        Self::ticks_until_tier_up(this) == 0
    }

    pub unsafe fn ResetLastTierUpTick(this: *mut Self) {
        let tier_up_ticks = Self::ticks_until_tier_up(this);
        Self::set_ticks_until_tier_up(this, tier_up_ticks.wrapping_add(1));
    }

    pub unsafe fn TierUpTick(this: *mut Self) {
        let tier_up_ticks = Self::ticks_until_tier_up(this);
        if tier_up_ticks == 0 {
            return;
        }
        Self::set_ticks_until_tier_up(this, tier_up_ticks.wrapping_sub(1));
    }

    pub unsafe fn MarkTierUpForNextExec(this: *mut Self) { Self::set_ticks_until_tier_up(this, 0); }

    pub unsafe fn ShouldProduceBytecode(this: *mut Self) -> bool {
        (*v8_flags.p()).regexp_interpret_all.to_bool()
            || ((*v8_flags.p()).regexp_tier_up.to_bool() && !Self::MarkedForTierUp(this))
    }

    pub unsafe fn DiscardCompiledCodeForSerialization(this: *mut Self) {
        Self::clear_latin1_code(this);
        Self::clear_uc16_code(this);
        Self::clear_latin1_bytecode(this);
        Self::clear_uc16_bytecode(this);
    }

    /// Sets the bytecode as well as initializing trampoline slots to the
    /// RegExpExperimentalTrampoline.
    pub unsafe fn SetBytecodeForExperimental(
        this: *mut Self,
        isolate: *mut Isolate,
        bytecode: internal_Tagged_c3d49<TrustedByteArray>,
    ) {
        Self::set_latin1_bytecode(this, bytecode, UPDATE_WRITE_BARRIER);
        Self::set_uc16_bytecode(this, bytecode, UPDATE_WRITE_BARRIER);
        let trampoline = Builtins::code_handle(Isolate::builtins(isolate), builtin::RegExpExperimentalTrampoline)
            .internal_op_deref_const_a21ff();
        Self::set_latin1_code(this, trampoline, UPDATE_WRITE_BARRIER);
        Self::set_uc16_code(this, trampoline, UPDATE_WRITE_BARRIER);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRegExp {
    pub base: JSObject,
    pub data_: TrustedPointerMember<RegExpData>,
    pub flags_: TaggedMember<Object>,
}
const _: () = assert!(JSRegExp::kNone as i32 == crate::include::v8_regexp::RegExp::kNone as i32);
const _: () = assert!(JSRegExp::kHasIndices as i32 == crate::include::v8_regexp::RegExp::kHasIndices as i32);
const _: () = assert!(JSRegExp::kHasIndices as i32 == flag::kHasIndices);
const _: () = assert!(JSRegExp::kGlobal as i32 == crate::include::v8_regexp::RegExp::kGlobal as i32);
const _: () = assert!(JSRegExp::kGlobal as i32 == flag::kGlobal);
const _: () = assert!(JSRegExp::kIgnoreCase as i32 == crate::include::v8_regexp::RegExp::kIgnoreCase as i32);
const _: () = assert!(JSRegExp::kIgnoreCase as i32 == flag::kIgnoreCase);
const _: () = assert!(JSRegExp::kLinear as i32 == crate::include::v8_regexp::RegExp::kLinear as i32);
const _: () = assert!(JSRegExp::kLinear as i32 == flag::kLinear);
const _: () = assert!(JSRegExp::kMultiline as i32 == crate::include::v8_regexp::RegExp::kMultiline as i32);
const _: () = assert!(JSRegExp::kMultiline as i32 == flag::kMultiline);
const _: () = assert!(JSRegExp::kDotAll as i32 == crate::include::v8_regexp::RegExp::kDotAll as i32);
const _: () = assert!(JSRegExp::kDotAll as i32 == flag::kDotAll);
const _: () = assert!(JSRegExp::kUnicode as i32 == crate::include::v8_regexp::RegExp::kUnicode as i32);
const _: () = assert!(JSRegExp::kUnicode as i32 == flag::kUnicode);
const _: () = assert!(JSRegExp::kUnicodeSets as i32 == crate::include::v8_regexp::RegExp::kUnicodeSets as i32);
const _: () = assert!(JSRegExp::kUnicodeSets as i32 == flag::kUnicodeSets);
const _: () = assert!(JSRegExp::kSticky as i32 == crate::include::v8_regexp::RegExp::kSticky as i32);
const _: () = assert!(JSRegExp::kSticky as i32 == flag::kSticky);

pub type JSRegExp_Flag = u32;
impl JSRegExp {
    pub const kNone: JSRegExp_Flag = 0;
    pub const kGlobal: JSRegExp_Flag = BitField_bool_0_1::base_kMask_7f9bd;
    pub const kIgnoreCase: JSRegExp_Flag = BitField_bool_1_1::base_kMask_abb4b;
    pub const kMultiline: JSRegExp_Flag = BitField_bool_2_1::base_kMask_79836;
    pub const kSticky: JSRegExp_Flag = BitField_bool_3_1::base_kMask_5ca20;
    pub const kUnicode: JSRegExp_Flag = BitField_bool_4_1::base_kMask_3af7d;
    pub const kDotAll: JSRegExp_Flag = BitField_bool_5_1::base_kMask_1b288;
    pub const kLinear: JSRegExp_Flag = BitField_bool_6_1::base_kMask_f0941;
    pub const kHasIndices: JSRegExp_Flag = BitField_bool_7_1::base_kMask_b92b5;
    pub const kUnicodeSets: JSRegExp_Flag = BitField_bool_8_1::base_kMask_60a10;

    pub const kFlagCount: i32 = 9;

    #[inline]
    pub unsafe fn AsJSRegExpFlags(f: Flags<i32>) -> Flags<u32> { <Flags<u32>>::base_new_T_8f479(f.to_i32() as u32) }

    #[inline]
    pub unsafe fn AsRegExpFlags(f: Flags<u32>) -> Flags<i32> { <Flags<i32>>::base_new_T_8f479(f.to_u32() as i32) }

    #[inline]
    pub unsafe fn FlagFromChar(c: i8) -> __Cr_optional_15d95<i32> {
        let mut f = TryFlagFromChar(c);
        if !f.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return f;
        }
        if *__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut f) == flag::kLinear
            && !(*v8_flags.p()).enable_experimental_regexp_engine.to_bool()
        {
            return __Cr_optional_15d95::<i32>::__Cr_new_fc009();
        }
        f
    }

    /// Each capture (including the match itself) needs two registers.
    #[inline]
    pub unsafe fn RegistersForCaptureCount(count: i32) -> i32 { count.wrapping_add(1).wrapping_mul(2) }

    #[inline]
    pub unsafe fn CaptureCountForRegisters(register_count: i32) -> i32 { register_count.wrapping_sub(2) / 2 }

    /// ATOM regexps don't have captures.
    pub const kAtomCaptureCount: i32 = 0;

    pub const kAtomRegisterCount: i32 = 2;

    pub const kInObjectFieldCount: i32 = 1;

    /// The initial value of the last_index field on a new JSRegExp instance.
    pub const kInitialLastIndexValue: i32 = 0;

    #[inline]
    pub unsafe fn Size() -> i32 { Self::kSize }

    /// Descriptor array index to important methods in the prototype.
    pub const kExecFunctionDescriptorIndex: i32 = 1;

    pub const kSymbolMatchFunctionDescriptorIndex: i32 = 15;

    pub const kSymbolMatchAllFunctionDescriptorIndex: i32 = 16;

    pub const kSymbolReplaceFunctionDescriptorIndex: i32 = 17;

    pub const kSymbolSearchFunctionDescriptorIndex: i32 = 18;

    pub const kSymbolSplitFunctionDescriptorIndex: i32 = 19;

    /// The uninitialized value for a regexp code object.
    pub const kUninitializedValue: i32 = -1;

    /// If the backtrack limit is set to this marker value, no limit is applied.
    pub const kNoBacktrackLimit: u32 = 0;

    /// The heuristic value for the length of the subject string for which we
    /// tier-up to the compiler immediately, instead of using the interpreter.
    pub const kTierUpForSubjectLengthValue: i32 = 1000;

    pub const kHeaderSize: i32 = size_of::<Self>() as i32;

    pub const kLastIndexOffset: i32 = Self::kHeaderSize;

    pub const kSize: i32 = Self::kHeaderSize + Self::kInObjectFieldCount * kTaggedSize;
}

#[inline]
pub unsafe fn op_or(lhs: JSRegExp_Flag, rhs: JSRegExp_Flag) -> Flags<u32> {
    base_op_or_T_T_bc933(<Flags<u32>>::base_new_T_a7beb(lhs), rhs)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpData {
    pub base: ExposedTrustedObject,
    pub type_tag_: TaggedMember<Smi>,
    pub original_source_: TaggedMember<String_>,
    pub escaped_source_: TaggedMember<String_>,
    pub flags_: TaggedMember<Smi>,
    pub wrapper_: TaggedMember<RegExpDataWrapper>,
    pub quick_check_mask_: u32,
    pub quick_check_value_: u32,
    /// One bit per latin-1 character.  Set means no match can begin with that
    /// character; clear means "maybe".
    ///
    /// TODO(jgruber): Move the quick-check fields down to IrRegExpData.  Only
    /// Irregexp ever fills them in, so ATOM data pays 40 bytes for nothing.
    /// EXPERIMENTAL data is already an IrRegExpData, but shares the exec path's
    /// check with IRREGEXP and does not fill the fields in either, so the fields
    /// stay dead there whichever class they live on.
    pub quick_check_reject_bitset_: [u32; RegExpData::kQuickCheckBitsetWords as usize],
    pub internal_flags_: u32,
}

pub type RegExpData_Type = u8;
pub mod reg_exp_data_type {
    /// A simple string match.
    pub const ATOM: u8 = 0;
    /// Compiled with Irregexp (code or bytecode).
    pub const IRREGEXP: u8 = 1;
    /// Compiled to use the experimental linear time engine.
    pub const EXPERIMENTAL: u8 = 2;
}

impl RegExpData {
    /// The first-character bitset covers the latin-1 range, one bit per character.
    pub const kQuickCheckBitsetChars: i32 = 256;

    pub const kQuickCheckBitsetBitsPerWord: i32 = 32;

    pub const kQuickCheckBitsetWords: i32 = Self::kQuickCheckBitsetChars / Self::kQuickCheckBitsetBitsPerWord;

    /// Where |c| lives in the bitset: which word to load, and which bit to test
    /// in it.  For 'a' (97) that is word 3, bit 1.
    #[inline]
    pub unsafe fn QuickCheckBitsetBit(c: u8) -> pair<i32, u32> {
        pair::<i32, u32>::__Cr_new_T_T_155_a811d(
            c as i32 / Self::kQuickCheckBitsetBitsPerWord,
            1u32.wrapping_shl((c as i32 % Self::kQuickCheckBitsetBitsPerWord) as u32),
        )
    }
}

/// Flags not exposed to JS, stored separately from flags_ above.
/// TODO(jgruber): Merge these into flags_, which has spare bits.
pub type RegExpData_InternalFlag = u32;
impl RegExpData {
    /// Set if either quick-check filter was built.  Most regexps get neither,
    /// so this lets the exec path skip straight past both with one test
    /// instead of loading the subject and running the bitset check to find out.
    pub const kHasQuickCheck: RegExpData_InternalFlag = 1 << 0;

    #[inline]
    pub unsafe fn TypeSupportsCaptures(t: RegExpData_Type) -> bool {
        t == reg_exp_data_type::IRREGEXP || t == reg_exp_data_type::EXPERIMENTAL
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpDataWrapper {
    pub base: Struct,
    pub data_: TrustedPointerMember<RegExpData>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomRegExpData {
    pub base: RegExpData,
    pub pattern_: TaggedMember<String_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IrRegExpData {
    pub base: RegExpData,
    pub latin1_bytecode_: TaggedMember_TrustedByteArray_f465,
    pub uc16_bytecode_: TaggedMember_TrustedByteArray_f465,
    pub capture_name_map_: TaggedMember_7b52,
    pub latin1_code_: TrustedPointerMember<Code>,
    pub uc16_code_: TrustedPointerMember<Code>,
    pub max_register_count_: TaggedMember<Smi>,
    pub capture_count_: TaggedMember<Smi>,
    pub ticks_until_tier_up_: TaggedMember<Smi>,
    pub backtrack_limit_: TaggedMember<Smi>,
    pub bit_field_: SmiBitFieldMember<IrRegExpData_Bits>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IrRegExpData_Bits {
    pub base: BitFieldGroup<IrRegExpData_Bits, u32>,
}

impl IrRegExpData_Bits {
    #[inline]
    pub unsafe fn new_u32(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::internal_new_19a1f() } }

    #[inline]
    pub unsafe fn with_can_be_zero_length(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_a0e89::<0, { BitField_bool_0_1::base_kMask_7f9bd }, { base_kShift_185f4 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn with_is_linear_executable(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_a0e89::<1, { BitField_bool_1_1::base_kMask_abb4b }, { base_kShift_41d33 }>(
                value,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRegExpResult {
    pub base: JSArray,
}

impl JSRegExpResult {
    // TODO(joshualitt): We would like to add printers and verifiers to
    // JSRegExpResult, and maybe JSRegExpResultIndices, but both have the same
    // instance type as JSArray.

    /// Slot indices of the in-object properties, relative to JSArray::kHeaderSize.
    pub const kIndexSlotIndex: i32 = 0;

    pub const kInputSlotIndex: i32 = 1;

    pub const kGroupsSlotIndex: i32 = 2;

    pub const kRegexpInputSlotIndex: i32 = 3;

    pub const kRegexpLastIndexSlotIndex: i32 = 4;

    pub const kInObjectPropertyCount: i32 = 5;

    pub const kIndexOffset: i32 = JSArray::kHeaderSize + Self::kIndexSlotIndex * kTaggedSize;

    pub const kInputOffset: i32 = JSArray::kHeaderSize + Self::kInputSlotIndex * kTaggedSize;

    pub const kGroupsOffset: i32 = JSArray::kHeaderSize + Self::kGroupsSlotIndex * kTaggedSize;

    pub const kRegexpInputOffset: i32 = JSArray::kHeaderSize + Self::kRegexpInputSlotIndex * kTaggedSize;

    pub const kRegexpLastIndexOffset: i32 = JSArray::kHeaderSize + Self::kRegexpLastIndexSlotIndex * kTaggedSize;

    pub const kSize: i32 = JSArray::kHeaderSize + Self::kInObjectPropertyCount * kTaggedSize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRegExpResultWithIndices {
    pub base: JSRegExpResult,
}

impl JSRegExpResultWithIndices {
    /// Additional in-object property past JSRegExpResult's fields.
    pub const kAdditionalInObjectPropertyCount: i32 = 1;

    pub const kIndicesOffset: i32 = JSRegExpResult::kSize;

    pub const kSize: i32 = JSRegExpResult::kSize + Self::kAdditionalInObjectPropertyCount * kTaggedSize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRegExpResultIndices {
    pub base: JSArray,
}

impl JSRegExpResultIndices {
    pub const kGroupsSlotIndex: i32 = 0;

    pub const kInObjectPropertyCount: i32 = 1;

    pub const kGroupsOffset: i32 = JSArray::kHeaderSize + Self::kGroupsSlotIndex * kTaggedSize;

    pub const kSize: i32 = JSArray::kHeaderSize + Self::kInObjectPropertyCount * kTaggedSize;

    /// Descriptor index of groups.
    pub const kGroupsDescriptorIndex: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRegExpConstructor {
    pub base: JSFunctionWithPrototype,
}
