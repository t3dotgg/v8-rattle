// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-regexp-inl.h, src/objects/js-regexp.cc, src/objects/js-regexp.h

use crate::builtin_definitions::builtin;
use crate::include::v8_maybe::{Nothing_ShouldThrow, kNullMaybe};
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::bit_field::{
    BitField_bool_0_1, BitField_bool_1_1, BitField_bool_2_1, BitField_bool_3_1, BitField_bool_4_1, BitField_bool_5_1,
    BitField_bool_6_1, BitField_bool_7_1, BitField_bool_8_1,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::memory::ReadUnalignedValue_u32;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::Vector_const_u8;
use crate::src::builtins::builtins::Builtins;
use crate::src::common::globals::{AllocationHint, allocation_type, kTaggedSize, new_js_object_type, store_origin};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::flags::{Flags, base_Flags_Flag_u32_bca5a, base_op_and_Flags_Flag_u32_ref_Flag_013a6, op_and};
use crate::src::copies::lib::__optional::optional::{optional_Flag, optional_Flags_Flag_u32};
use crate::src::copies::lib::__utility::pair::{get_0_i32_u32_616, get_1_i32_u32_616, pair_i32_u32};
use crate::src::copies::lib::array::array_i8_10;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_FixedArray, DirectHandle_FixedArrayBase, DirectHandle_HeapObject, DirectHandle_JSAny,
    DirectHandle_JSArray, DirectHandle_JSFunction, DirectHandle_JSPrototype, DirectHandle_JSRegExp,
    DirectHandle_JSRegExpResultIndices, DirectHandle_Map, DirectHandle_Name, DirectHandle_Null, DirectHandle_Object,
    DirectHandle_RegExpData, DirectHandle_RegExpMatchInfo, DirectHandle_Smi, DirectHandle_String_,
    DirectHandle_TrustedFixedArray, direct_handle_TrustedFixedArray,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_AllocationSite, MaybeDirectHandle_JSRegExp, kNullMaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::bit_field_group::internal_BitFieldGroup_Bits_u32_8de45;
use crate::src::objects::casting::{
    Cast_4ff1, Cast_JSArray_Object_DirectHandle, Cast_JSFunction_Object_Tagged, Cast_JSRegExp_JSObject_Handle,
    Cast_NameDictionary_9e3a, Cast_Smi_Object_Tagged, Cast_String__Object_Tagged, TrustedCast_IrRegExpData_2832,
    TrustedCast_IrRegExpData_RegExpData, UncheckedCast_IrRegExpData_RegExpData,
};
use crate::src::objects::dictionary::{BaseNameDictionary_NameDictionary_b017, Dictionary_NameDictionary_67b6};
use crate::src::objects::elements_kind::PACKED_SMI_ELEMENTS;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{TaggedArrayBase_FixedArray_Object, TaggedArrayBase_bb52};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::hash_table::HashTable_NameDictionary_bcd9;
use crate::src::objects::heap_object::{AllocationWitness, HeapObject, IsJSFunction};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::{JSFunction, JSFunctionWithPrototype};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::property_details::{PropertyDetails, property_cell_type};
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{FlatStringReader, String_};
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{
    Tagged_Code, Tagged_HeapObject, Tagged_Object, Tagged_RegExpData, Tagged_RegExpDataWrapper, Tagged_String_,
    Tagged_TrustedByteArray, Tagged_TrustedFixedArray,
};
use crate::src::objects::tagged_field::{
    SmiBitFieldMember_Bits, TaggedField_Object_20, TaggedMember_7b52, TaggedMember_Object,
    TaggedMember_RegExpDataWrapper, TaggedMember_Smi, TaggedMember_String_, TaggedMember_TrustedByteArray_f465,
};
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::regexp::regexp::RegExp;
use crate::src::regexp::regexp_flags::{TryFlagFromChar, flag};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer::{CodePointerMember, TrustedPointerMember_RegExpData_7_7};

impl JSRegExp {
    #[inline]
    pub unsafe fn last_index(this: *const Self) -> Tagged_Object {
        TaggedField_Object_20::load(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base), 0)
    }

    #[inline]
    pub unsafe fn set_last_index(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedField_Object_20::store(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base), value);
        WriteBarrier::ForValue_Object_CompressedMaybeObjectSlot(
            &raw mut (*this).base.base.base,
            HeapObject::RawMaybeWeakField(&raw const (*this).base.base.base, Self::kLastIndexOffset),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn source(this: *const Self, isolate: IsolateForSandbox) -> Tagged_String_ {
        RegExpData::escaped_source(Self::data(this, isolate).op_arrow())
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> base_Flags_Flag_u32_bca5a {
        let smi = Cast_Smi_Object_Tagged((*this).flags_.load(), SourceLocation::CurrentIfDebug());
        base_Flags_Flag_u32_bca5a::new_u32(smi.value() as u32)
    }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store(&raw mut (*this).flags_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn data(this: *const Self, isolate: IsolateForSandbox) -> Tagged_RegExpData {
        TrustedPointerMember_RegExpData_7_7::load(&raw const (*this).data_, isolate)
    }

    #[inline]
    pub unsafe fn set_data(this: *mut Self, value: Tagged_RegExpData, mode: WriteBarrierMode) {
        TrustedPointerMember_RegExpData_7_7::store(
            &raw mut (*this).data_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_data(this: *const Self) -> bool {
        !TrustedPointerMember_RegExpData_7_7::is_empty(&raw const (*this).data_)
    }

    #[inline]
    pub unsafe fn clear_data(this: *mut Self) {
        TrustedPointerMember_RegExpData_7_7::clear(&raw mut (*this).data_, &raw mut (*this).base.base.base);
    }

    // static
    #[inline]
    pub unsafe fn FlagsToString(flags: base_Flags_Flag_u32_bca5a, out_buffer: *mut array_i8_10) -> *const i8 {
        let mut cursor: i32 = 0;
        let buffer: *mut array_i8_10 = out_buffer;
        if base_op_and_Flags_Flag_u32_ref_Flag_013a6(flags, Self::kHasIndices).to_u32() != 0 {
            let v_1 = cursor;
            cursor = v_1.wrapping_add(1);
            *array_i8_10::op_index(buffer, v_1 as usize) = b'd' as i8;
        }
        if base_op_and_Flags_Flag_u32_ref_Flag_013a6(flags, Self::kGlobal).to_u32() != 0 {
            let v_2 = cursor;
            cursor = v_2.wrapping_add(1);
            *array_i8_10::op_index(buffer, v_2 as usize) = b'g' as i8;
        }
        if base_op_and_Flags_Flag_u32_ref_Flag_013a6(flags, Self::kIgnoreCase).to_u32() != 0 {
            let v_3 = cursor;
            cursor = v_3.wrapping_add(1);
            *array_i8_10::op_index(buffer, v_3 as usize) = b'i' as i8;
        }
        if base_op_and_Flags_Flag_u32_ref_Flag_013a6(flags, Self::kLinear).to_u32() != 0 {
            let v_4 = cursor;
            cursor = v_4.wrapping_add(1);
            *array_i8_10::op_index(buffer, v_4 as usize) = b'l' as i8;
        }
        if base_op_and_Flags_Flag_u32_ref_Flag_013a6(flags, Self::kMultiline).to_u32() != 0 {
            let v_5 = cursor;
            cursor = v_5.wrapping_add(1);
            *array_i8_10::op_index(buffer, v_5 as usize) = b'm' as i8;
        }
        if base_op_and_Flags_Flag_u32_ref_Flag_013a6(flags, Self::kDotAll).to_u32() != 0 {
            let v_6 = cursor;
            cursor = v_6.wrapping_add(1);
            *array_i8_10::op_index(buffer, v_6 as usize) = b's' as i8;
        }
        if base_op_and_Flags_Flag_u32_ref_Flag_013a6(flags, Self::kUnicode).to_u32() != 0 {
            let v_7 = cursor;
            cursor = v_7.wrapping_add(1);
            *array_i8_10::op_index(buffer, v_7 as usize) = b'u' as i8;
        }
        if base_op_and_Flags_Flag_u32_ref_Flag_013a6(flags, Self::kUnicodeSets).to_u32() != 0 {
            let v_8 = cursor;
            cursor = v_8.wrapping_add(1);
            *array_i8_10::op_index(buffer, v_8 as usize) = b'v' as i8;
        }
        if base_op_and_Flags_Flag_u32_ref_Flag_013a6(flags, Self::kSticky).to_u32() != 0 {
            let v_9 = cursor;
            cursor = v_9.wrapping_add(1);
            *array_i8_10::op_index(buffer, v_9 as usize) = b'y' as i8;
        }
        let v_10 = cursor;
        cursor = v_10.wrapping_add(1);
        *array_i8_10::op_index(buffer, v_10 as usize) = 0;
        array_i8_10::data(buffer)
    }
}

impl RegExpData {
    #[inline]
    pub unsafe fn type_tag(this: *const Self) -> RegExpData_Type { (*this).type_tag_.load().value() as RegExpData_Type }

    #[inline]
    pub unsafe fn set_type_tag(this: *mut Self, type_: RegExpData_Type) {
        TaggedMember_Smi::store(
            &raw mut (*this).type_tag_,
            this as *mut HeapObject,
            Smi::internal_FromEnum_Type_Type_92_02278(type_),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn original_source(this: *const Self) -> Tagged_String_ { (*this).original_source_.load() }

    #[inline]
    pub unsafe fn set_original_source(this: *mut Self, value: Tagged_String_, mode: WriteBarrierMode) {
        TaggedMember_String_::store(&raw mut (*this).original_source_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn escaped_source(this: *const Self) -> Tagged_String_ { (*this).escaped_source_.load() }

    #[inline]
    pub unsafe fn set_escaped_source(this: *mut Self, value: Tagged_String_, mode: WriteBarrierMode) {
        TaggedMember_String_::store(&raw mut (*this).escaped_source_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> base_Flags_Flag_u32_bca5a {
        base_Flags_Flag_u32_bca5a::new_u32((*this).flags_.load().value() as u32)
    }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, flags: base_Flags_Flag_u32_bca5a) {
        TaggedMember_Smi::store(
            &raw mut (*this).flags_,
            this as *mut HeapObject,
            Smi::FromInt(flags.to_u32() as i32),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn wrapper(this: *const Self) -> Tagged_RegExpDataWrapper { (*this).wrapper_.load() }

    #[inline]
    pub unsafe fn set_wrapper(this: *mut Self, value: Tagged_RegExpDataWrapper, mode: WriteBarrierMode) {
        TaggedMember_RegExpDataWrapper::store(&raw mut (*this).wrapper_, this as *mut HeapObject, value, mode);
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
                return IrRegExpData::capture_count(UncheckedCast_IrRegExpData_RegExpData(this).op_arrow());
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
        (*this).data_ = TrustedPointerMember_RegExpData_7_7::new();
    }

    #[inline]
    pub unsafe fn data(this: *const Self, isolate: IsolateForSandbox) -> Tagged_RegExpData {
        TrustedPointerMember_RegExpData_7_7::load(&raw const (*this).data_, isolate)
    }

    #[inline]
    pub unsafe fn set_data(this: *mut Self, value: Tagged_RegExpData, mode: WriteBarrierMode) {
        TrustedPointerMember_RegExpData_7_7::store(&raw mut (*this).data_, &raw mut (*this).base.base, value, mode);
    }
}

impl AtomRegExpData {
    #[inline]
    pub unsafe fn pattern(this: *const Self) -> Tagged_String_ { (*this).pattern_.load() }

    #[inline]
    pub unsafe fn set_pattern(this: *mut Self, value: Tagged_String_, mode: WriteBarrierMode) {
        TaggedMember_String_::store(&raw mut (*this).pattern_, this as *mut HeapObject, value, mode);
    }
}

impl IrRegExpData {
    #[inline]
    pub unsafe fn latin1_code(this: *const Self, isolate: IsolateForSandbox) -> Tagged_Code {
        CodePointerMember::load(&raw const (*this).latin1_code_, isolate)
    }

    #[inline]
    pub unsafe fn set_latin1_code(this: *mut Self, value: Tagged_Code, mode: WriteBarrierMode) {
        CodePointerMember::store(&raw mut (*this).latin1_code_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn has_latin1_code(this: *const Self) -> bool {
        !CodePointerMember::is_empty(&raw const (*this).latin1_code_)
    }

    #[inline]
    pub unsafe fn clear_latin1_code(this: *mut Self) {
        CodePointerMember::clear(&raw mut (*this).latin1_code_, this as *mut HeapObject);
    }

    #[inline]
    pub unsafe fn uc16_code(this: *const Self, isolate: IsolateForSandbox) -> Tagged_Code {
        CodePointerMember::load(&raw const (*this).uc16_code_, isolate)
    }

    #[inline]
    pub unsafe fn set_uc16_code(this: *mut Self, value: Tagged_Code, mode: WriteBarrierMode) {
        CodePointerMember::store(&raw mut (*this).uc16_code_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn has_uc16_code(this: *const Self) -> bool {
        !CodePointerMember::is_empty(&raw const (*this).uc16_code_)
    }

    #[inline]
    pub unsafe fn clear_uc16_code(this: *mut Self) {
        CodePointerMember::clear(&raw mut (*this).uc16_code_, this as *mut HeapObject);
    }

    #[inline]
    pub unsafe fn has_code(this: *const Self, is_one_byte: bool) -> bool {
        if is_one_byte { Self::has_latin1_code(this) } else { Self::has_uc16_code(this) }
    }

    #[inline]
    pub unsafe fn set_code(this: *mut Self, is_one_byte: bool, code: Tagged_Code) {
        if is_one_byte {
            Self::set_latin1_code(this, code, UPDATE_WRITE_BARRIER);
        } else {
            Self::set_uc16_code(this, code, UPDATE_WRITE_BARRIER);
        }
    }

    #[inline]
    pub unsafe fn code(this: *const Self, isolate: IsolateForSandbox, is_one_byte: bool) -> Tagged_Code {
        if is_one_byte { Self::latin1_code(this, isolate) } else { Self::uc16_code(this, isolate) }
    }

    #[inline]
    pub unsafe fn latin1_bytecode(this: *const Self) -> Tagged_TrustedByteArray { (*this).latin1_bytecode_.load() }

    #[inline]
    pub unsafe fn set_latin1_bytecode(this: *mut Self, value: Tagged_TrustedByteArray, mode: WriteBarrierMode) {
        TaggedMember_TrustedByteArray_f465::store(
            &raw mut (*this).latin1_bytecode_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_latin1_bytecode(this: *const Self) -> bool { !(*this).latin1_bytecode_.load().base.is_null() }

    #[inline]
    pub unsafe fn clear_latin1_bytecode(this: *mut Self) {
        TaggedMember_TrustedByteArray_f465::store(
            &raw mut (*this).latin1_bytecode_,
            this as *mut HeapObject,
            Tagged_TrustedByteArray::new(),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn uc16_bytecode(this: *const Self) -> Tagged_TrustedByteArray { (*this).uc16_bytecode_.load() }

    #[inline]
    pub unsafe fn set_uc16_bytecode(this: *mut Self, value: Tagged_TrustedByteArray, mode: WriteBarrierMode) {
        TaggedMember_TrustedByteArray_f465::store(
            &raw mut (*this).uc16_bytecode_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_uc16_bytecode(this: *const Self) -> bool { !(*this).uc16_bytecode_.load().base.is_null() }

    #[inline]
    pub unsafe fn clear_uc16_bytecode(this: *mut Self) {
        TaggedMember_TrustedByteArray_f465::store(
            &raw mut (*this).uc16_bytecode_,
            this as *mut HeapObject,
            Tagged_TrustedByteArray::new(),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn capture_name_map(this: *const Self) -> Tagged_TrustedFixedArray { (*this).capture_name_map_.load() }

    #[inline]
    pub unsafe fn set_capture_name_map_Tagged_TrustedFixedArray(
        this: *mut Self,
        value: Tagged_TrustedFixedArray,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_7b52::store(&raw mut (*this).capture_name_map_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn set_capture_name_map(this: *mut Self, value: DirectHandle_TrustedFixedArray) {
        if value.is_null() {
            Self::clear_capture_name_map(this);
        } else {
            Self::set_capture_name_map_Tagged_TrustedFixedArray(this, value.op_deref(), UPDATE_WRITE_BARRIER);
        }
    }

    #[inline]
    pub unsafe fn has_capture_name_map(this: *const Self) -> bool { !(*this).capture_name_map_.load().base.is_null() }

    #[inline]
    pub unsafe fn clear_capture_name_map(this: *mut Self) {
        TaggedMember_7b52::store(
            &raw mut (*this).capture_name_map_,
            this as *mut HeapObject,
            Tagged_TrustedFixedArray::new(),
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
    pub unsafe fn set_bytecode(this: *mut Self, is_one_byte: bool, bytecode: Tagged_TrustedByteArray) {
        if is_one_byte {
            Self::set_latin1_bytecode(this, bytecode, UPDATE_WRITE_BARRIER);
        } else {
            Self::set_uc16_bytecode(this, bytecode, UPDATE_WRITE_BARRIER);
        }
    }

    #[inline]
    pub unsafe fn bytecode(this: *const Self, is_one_byte: bool) -> Tagged_TrustedByteArray {
        if is_one_byte { Self::latin1_bytecode(this) } else { Self::uc16_bytecode(this) }
    }

    #[inline]
    pub unsafe fn max_register_count(this: *const Self) -> i32 { (*this).max_register_count_.load().value() }

    #[inline]
    pub unsafe fn set_max_register_count(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).max_register_count_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn capture_count(this: *const Self) -> i32 { (*this).capture_count_.load().value() }

    #[inline]
    pub unsafe fn set_capture_count(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).capture_count_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn ticks_until_tier_up(this: *const Self) -> i32 { (*this).ticks_until_tier_up_.load().value() }

    #[inline]
    pub unsafe fn set_ticks_until_tier_up(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).ticks_until_tier_up_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn backtrack_limit(this: *const Self) -> i32 { (*this).backtrack_limit_.load().value() }

    #[inline]
    pub unsafe fn set_backtrack_limit(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).backtrack_limit_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn bit_field(this: *const Self) -> IrRegExpData_Bits { (*this).bit_field_.load() }

    #[inline]
    pub unsafe fn set_bit_field(this: *mut Self, value: IrRegExpData_Bits) {
        SmiBitFieldMember_Bits::store(&raw mut (*this).bit_field_, value);
    }

    #[inline]
    pub unsafe fn can_be_zero_length(this: *const Self) -> bool { Self::bit_field(this).base.get_BitField_bool_0_1() }

    #[inline]
    pub unsafe fn set_can_be_zero_length(this: *mut Self, value: bool) {
        Self::set_bit_field(this, Self::bit_field(this).base.with_BitField_bool_0_1(value));
    }

    #[inline]
    pub unsafe fn is_linear_executable(this: *const Self) -> bool { Self::bit_field(this).base.get_BitField_bool_1_1() }
}

impl JSRegExpResultIndices {
    pub unsafe fn BuildIndices(
        isolate: *mut Isolate,
        match_info: DirectHandle_RegExpMatchInfo,
        re_data: DirectHandle_RegExpData,
    ) -> DirectHandle_JSRegExpResultIndices {
        let indices = DirectHandle_JSRegExpResultIndices::new_JSRegExpResultIndices(Cast_4ff1(
            Factory::NewJSObjectFromMap(
                Isolate::factory(isolate),
                DirectHandle_Map::new_Map(Isolate::regexp_result_indices_map(isolate)),
                allocation_type::kYoung,
                MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        ));
        // Initialize indices length to avoid having a partially initialized object
        // should GC be triggered by creating a NewFixedArray.
        JSArray::set_length(indices.op_arrow().op_arrow().op_arrow() as *mut JSArray, Smi::zero());
        // Build indices array from RegExpMatchInfo.
        let num_indices = RegExpMatchInfo::number_of_capture_registers(match_info.op_arrow().op_arrow().op_arrow());
        let num_results: i32 = num_indices >> 1;
        let indices_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            num_results as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        JSArray::SetContent(
            isolate,
            DirectHandle_JSArray::new_JSRegExpResultIndices(indices),
            DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(indices_array),
        );
        for i in 0..num_results {
            let start_offset = RegExpMatchInfo::capture(
                match_info.op_arrow().op_arrow().op_arrow(),
                RegExpMatchInfo::capture_start_index(i),
            );
            let end_offset = RegExpMatchInfo::capture(
                match_info.op_arrow().op_arrow().op_arrow(),
                RegExpMatchInfo::capture_end_index(i),
            );
            // Any unmatched captures are set to undefined, otherwise we set them to a
            // subarray of the indices.
            if start_offset == -1 {
                TaggedArrayBase_FixedArray_Object::set(
                    indices_array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    i as u32,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
                    ),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
            } else {
                let indices_sub_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    2,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                ));
                TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                    indices_sub_array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    0,
                    Smi::FromInt(start_offset),
                );
                TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                    indices_sub_array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    1,
                    Smi::FromInt(end_offset),
                );
                let indices_sub_jsarray = DirectHandle_JSArray::new_JSArray(Factory::NewJSArrayWithElements_u32(
                    Isolate::factory(isolate),
                    DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(indices_sub_array),
                    PACKED_SMI_ELEMENTS,
                    2,
                    allocation_type::kYoung,
                ));
                TaggedArrayBase_FixedArray_Object::set(
                    indices_array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    i as u32,
                    Tagged_Object::new_TaggedImpl_1_usize(indices_sub_jsarray.op_deref().base.base),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
            }
        }
        // If there are no capture groups, set the groups property to undefined.
        let groups_index = FieldIndex::ForDescriptor(
            HeapObject::map(&raw const (*indices.op_arrow().op_arrow().op_arrow()).base.base.base.base),
            InternalIndex::new(Self::kGroupsDescriptorIndex as usize),
        );
        if RegExpData::type_tag(re_data.op_arrow().op_arrow().op_arrow()) != reg_exp_data_type::IRREGEXP
            || !IrRegExpData::has_capture_name_map(
                TrustedCast_IrRegExpData_2832(re_data, SourceLocation::CurrentIfDebug())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
            )
        {
            JSObject::FastPropertyAtPut(
                &raw mut (*indices.op_arrow().op_arrow().op_arrow()).base.base,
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
        let names = direct_handle_TrustedFixedArray(
            IrRegExpData::capture_name_map(
                TrustedCast_IrRegExpData_2832(re_data, SourceLocation::CurrentIfDebug())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
            ),
            isolate,
        );
        let num_names = (*SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
            &raw const (*names.op_arrow().op_arrow().op_arrow()).base.base,
        )) >> 1) as i32;
        let mut group_names = DirectHandle_HeapObject::new();
        group_names = DirectHandle_HeapObject::new_NameDictionary_DirectHandle_NameDictionary(
            Factory::NewNameDictionary(Isolate::factory(isolate), num_names),
        );
        let mut group_names_dict = Cast_NameDictionary_9e3a(group_names, SourceLocation::CurrentIfDebug());
        for i in 0..num_names {
            let base_offset: i32 = i.wrapping_mul(2);
            let name_offset = base_offset;
            let index_offset: i32 = base_offset.wrapping_add(1);
            let name = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
                Cast_String__Object_Tagged(
                    TaggedArrayBase_bb52::get(
                        names.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_bb52,
                        name_offset as u32,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let smi_index = Cast_Smi_Object_Tagged(
                TaggedArrayBase_bb52::get(
                    names.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_bb52,
                    index_offset as u32,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            let mut capture_indices = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                TaggedArrayBase_FixedArray_Object::get(
                    indices_array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    smi_index.value() as u32,
                ),
                isolate,
            );
            if !IsUndefined(capture_indices.op_deref()) {
                capture_indices = DirectHandle_Object::new_JSArray_DirectHandle_JSArray(
                    Cast_JSArray_Object_DirectHandle(capture_indices, SourceLocation::CurrentIfDebug()),
                );
            }
            let group_entry = HashTable_NameDictionary_bcd9::FindEntry_Isolate(
                &raw mut (*group_names_dict.op_arrow().op_arrow().op_arrow()).base.base.base,
                isolate,
                DirectHandle_Name::new_String__DirectHandle_String_(name),
            );
            // Duplicate group entries are possible if the capture groups are in
            // different alternatives, i.e. only one of them can actually match.
            // Therefore when we find a duplicate entry, either the current entry is
            // undefined (didn't match anything) or the indices for the current capture
            // are undefined. In the latter case we don't do anything, in the former
            // case we update the entry.
            if group_entry.is_found() {
                if !IsUndefined(capture_indices.op_deref()) {
                    Dictionary_NameDictionary_67b6::ValueAtPut(
                        &raw mut (*group_names_dict.op_arrow().op_arrow().op_arrow()).base.base,
                        group_entry,
                        capture_indices.op_deref(),
                        UPDATE_WRITE_BARRIER,
                    );
                }
            } else {
                group_names_dict = BaseNameDictionary_NameDictionary_b017::Add_DirectHandle(
                    isolate,
                    group_names_dict,
                    DirectHandle_Name::new_String__DirectHandle_String_(name),
                    capture_indices,
                    PropertyDetails::Empty(property_cell_type::kNoCell),
                    std::ptr::null_mut::<InternalIndex>(),
                )
                .ToHandleChecked();
            }
        }
        // Convert group_names to a JSObject and store at the groups property of the
        // result indices.
        let elements = DirectHandle_FixedArrayBase::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
        let null = DirectHandle_Null::new_Null(FactoryBase_Factory::null_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ));
        let js_group_names = Factory::NewSlowJSObjectWithPropertiesAndElements(
            Isolate::factory(isolate),
            DirectHandle_JSPrototype::new_Null_DirectHandle_Null(null),
            group_names,
            elements,
        );
        JSObject::FastPropertyAtPut(
            &raw mut (*indices.op_arrow().op_arrow().op_arrow()).base.base,
            groups_index,
            Tagged_Object::new_TaggedImpl_1_usize(js_group_names.op_deref().base.base),
            UPDATE_WRITE_BARRIER,
        );
        indices
    }
}

impl JSRegExp {
    // static
    pub unsafe fn FlagsFromString(isolate: *mut Isolate, flags: DirectHandle_String_) -> optional_Flags_Flag_u32 {
        let length = String_::length(flags.op_arrow().op_arrow().op_arrow()) as i32;
        // A longer flags string cannot be valid.
        if length > Self::kFlagCount {
            return optional_Flags_Flag_u32::new();
        }
        let mut value = Flags::new();
        let mut reader = rt::room!(FlatStringReader);
        FlatStringReader::ctor(
            &raw mut reader,
            isolate,
            String_::Flatten_String__DirectHandle(isolate, flags, allocation_type::kYoung),
        );
        let _reader = rt::guard(&raw mut reader);
        for i in 0..length {
            let mut flag = Self::FlagFromChar(FlatStringReader::Get(&raw const reader, i as u32) as i8);
            if !flag.base.base.base.base.base.has_value() {
                return optional_Flags_Flag_u32::new();
            }
            if op_and(value, *optional_Flag::__Cr_value_6ccef(&raw mut flag)).to_i32() != 0 {
                return optional_Flags_Flag_u32::new();
            }
            Flags::op_or_assign(&raw mut value, *optional_Flag::__Cr_value_6ccef(&raw mut flag));
        }
        optional_Flags_Flag_u32::new_Flags_Flag_u32_0(Self::AsJSRegExpFlags(value))
    }

    // static
    pub unsafe fn StringFromFlags(isolate: *mut Isolate, flags: base_Flags_Flag_u32_bca5a) -> DirectHandle_String_ {
        rt::large!(buffer, array_i8_10);
        DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Self::FlagsToString(flags, buffer),
            allocation_type::kYoung,
        ))
    }

    // static
    pub unsafe fn New(
        isolate: *mut Isolate,
        original_source: DirectHandle_String_,
        flags: base_Flags_Flag_u32_bca5a,
        backtrack_limit: u32,
    ) -> MaybeDirectHandle_JSRegExp {
        let constructor = DirectHandle_JSFunction::new_JSFunction(Isolate::regexp_function(isolate));
        let regexp = DirectHandle_JSRegExp::new_JSRegExp(Cast_JSRegExp_JSObject_Handle(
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
        Self::clear_data(regexp.op_arrow().op_arrow().op_arrow());
        Self::Initialize_Flags_Flag_u32(isolate, regexp, original_source, flags, backtrack_limit)
    }

    // static
    pub unsafe fn Initialize(
        isolate: *mut Isolate,
        regexp: DirectHandle_JSRegExp,
        original_source: DirectHandle_String_,
        flags_string: DirectHandle_String_,
    ) -> MaybeDirectHandle_JSRegExp {
        let mut flags = Self::FlagsFromString(isolate, flags_string);
        if !flags.base.base.base.base.base.has_value()
            || !RegExp::VerifyFlags(Self::AsRegExpFlags(*optional_Flags_Flag_u32::value(&raw mut flags)))
        {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewSyntaxError_DirectHandle_String_(
                        Isolate::factory(isolate__),
                        message_template::kInvalidRegExpFlags,
                        flags_string,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_JSRegExp::new_NullMaybeType(kNullMaybe);
        }
        Self::Initialize_Flags_Flag_u32(
            isolate,
            regexp,
            original_source,
            *optional_Flags_Flag_u32::value(&raw mut flags),
            Self::kNoBacktrackLimit,
        )
    }

    // static
    pub unsafe fn Initialize_Flags_Flag_u32(
        isolate: *mut Isolate,
        regexp: DirectHandle_JSRegExp,
        mut original_source: DirectHandle_String_,
        flags: base_Flags_Flag_u32_bca5a,
        backtrack_limit: u32,
    ) -> MaybeDirectHandle_JSRegExp {
        let factory = Isolate::factory(isolate);
        // If source is the empty string we set it to "(?:)" instead as
        // suggested by ECMA-262, 5th, section 15.10.4.1.
        if String_::length(original_source.op_arrow().op_arrow().op_arrow()) == 0 {
            original_source = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::query_colon_string(
                factory as *mut FactoryBase_Factory,
            ));
        }
        original_source = String_::Flatten_String__DirectHandle(isolate, original_source, allocation_type::kYoung);
        if RegExp::Compile(isolate, regexp, original_source, Self::AsRegExpFlags(flags), backtrack_limit).IsEmpty() {
            return MaybeDirectHandle_JSRegExp::new_NullMaybeType(kNullMaybe);
        }
        Self::set_flags(
            regexp.op_arrow().op_arrow().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(flags.to_u32() as i32).base),
            UPDATE_WRITE_BARRIER,
        );
        let map = HeapObject::map(&raw const (*regexp.op_arrow().op_arrow().op_arrow()).base.base.base);
        let constructor = Map::GetConstructor(map.op_arrow());
        if IsJSFunction(constructor)
            && JSFunction::initial_map(
                Cast_JSFunction_Object_Tagged(constructor, SourceLocation::CurrentIfDebug()).op_arrow(),
            )
            .base
            .base
            .op_eq_1_usize(map.base.base)
        {
            // If we still have the original map, set in-object properties directly.
            JSObject::InObjectPropertyPutAtOffset(
                regexp.op_arrow().op_arrow().op_arrow() as *mut JSObject,
                Self::kLastIndexOffset,
                Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(Self::kInitialLastIndexValue).base),
                SKIP_WRITE_BARRIER,
            );
        } else if Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSRegExp(regexp),
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::lastIndex_string(
                factory as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_Smi_DirectHandle_Smi(DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(
                Smi::FromInt(Self::kInitialLastIndexValue),
                isolate,
            )),
            store_origin::kMaybeKeyed,
            Nothing_ShouldThrow(),
        )
        .IsEmpty()
        {
            return MaybeDirectHandle_JSRegExp::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle_JSRegExp::new_JSRegExp(regexp)
    }
}

impl RegExpData {
    pub unsafe fn HasCompiledCode(this: *const Self) -> bool {
        if Self::type_tag(this) != reg_exp_data_type::IRREGEXP {
            return false;
        }
        let re_data = TrustedCast_IrRegExpData_RegExpData(this);
        IrRegExpData::has_latin1_code(re_data.op_arrow()) || IrRegExpData::has_uc16_code(re_data.op_arrow())
    }

    pub unsafe fn QuickCheckRejects(this: *const Self, subject: Vector_const_u8, index: i32) -> bool {
        if (Self::internal_flags(this) & Self::kHasQuickCheck) == 0 {
            return false;
        }
        let remaining: i32 = subject.length().wrapping_sub(index);
        // The mask compares four characters at once, so it needs four to be left.
        // Near the end of the subject we skip it and fall through to the bitset,
        // which only ever looks at one.
        if Self::quick_check_mask(this) != 0 && remaining >= size_of::<u32>() as i32 {
            let chars = ReadUnalignedValue_u32(subject.begin().offset(index as isize) as usize);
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
        let word: *const i32 = get_0_i32_u32_616(&raw const parts);
        let bit: *const u32 = get_1_i32_u32_616(&raw const parts);
        (*(&raw const (*this).quick_check_reject_bitset_ as *const u32).offset(*word as isize) & *bit) != 0
    }
}

impl IrRegExpData {
    // Only irregexps are subject to tier-up.
    pub unsafe fn CanTierUp(this: *mut Self) -> bool {
        (*v8_flags.p()).regexp_tier_up.to_bool()
            && RegExpData::type_tag(this as *const RegExpData) == reg_exp_data_type::IRREGEXP
    }

    // An irregexp is considered to be marked for tier up if the tier-up ticks
    // value reaches zero.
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

    pub unsafe fn SetBytecodeForExperimental(
        this: *mut Self,
        isolate: *mut Isolate,
        bytecode: Tagged_TrustedByteArray,
    ) {
        Self::set_latin1_bytecode(this, bytecode, UPDATE_WRITE_BARRIER);
        Self::set_uc16_bytecode(this, bytecode, UPDATE_WRITE_BARRIER);
        let trampoline: Tagged_Code =
            Builtins::code_handle(Isolate::builtins(isolate), builtin::RegExpExperimentalTrampoline).op_deref();
        Self::set_latin1_code(this, trampoline, UPDATE_WRITE_BARRIER);
        Self::set_uc16_code(this, trampoline, UPDATE_WRITE_BARRIER);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRegExp {
    pub base: JSObject,
    pub data_: TrustedPointerMember_RegExpData_7_7,
    pub flags_: TaggedMember_Object,
}

pub type JSRegExp_Flag = u32;
impl JSRegExp {
    pub const kNone: JSRegExp_Flag = 0;
    pub const kGlobal: JSRegExp_Flag = BitField_bool_0_1::kMask;
    pub const kIgnoreCase: JSRegExp_Flag = BitField_bool_1_1::kMask;
    pub const kMultiline: JSRegExp_Flag = BitField_bool_2_1::kMask;
    pub const kSticky: JSRegExp_Flag = BitField_bool_3_1::kMask;
    pub const kUnicode: JSRegExp_Flag = BitField_bool_4_1::kMask;
    pub const kDotAll: JSRegExp_Flag = BitField_bool_5_1::kMask;
    pub const kLinear: JSRegExp_Flag = BitField_bool_6_1::kMask;
    pub const kHasIndices: JSRegExp_Flag = BitField_bool_7_1::kMask;
    pub const kUnicodeSets: JSRegExp_Flag = BitField_bool_8_1::kMask;

    pub const kFlagCount: i32 = 9;

    #[inline]
    pub unsafe fn AsJSRegExpFlags(f: Flags) -> base_Flags_Flag_u32_bca5a {
        base_Flags_Flag_u32_bca5a::new_u32(f.to_i32() as u32)
    }

    #[inline]
    pub unsafe fn AsRegExpFlags(f: base_Flags_Flag_u32_bca5a) -> Flags { Flags::new_i32(f.to_u32() as i32) }

    #[inline]
    pub unsafe fn FlagFromChar(c: i8) -> optional_Flag {
        let mut f = TryFlagFromChar(c);
        if !f.base.base.base.base.base.has_value() {
            return f;
        }
        if *optional_Flag::__Cr_value_6ccef(&raw mut f) == flag::kLinear
            && !(*v8_flags.p()).enable_experimental_regexp_engine.to_bool()
        {
            return optional_Flag::new();
        }
        f
    }

    // Each capture (including the match itself) needs two registers.
    #[inline]
    pub unsafe fn RegistersForCaptureCount(count: i32) -> i32 { count.wrapping_add(1).wrapping_mul(2) }

    #[inline]
    pub unsafe fn CaptureCountForRegisters(register_count: i32) -> i32 { register_count.wrapping_sub(2) / 2 }

    // ATOM regexps don't have captures.
    pub const kAtomCaptureCount: i32 = 0;

    pub const kAtomRegisterCount: i32 = 2;

    pub const kInObjectFieldCount: i32 = 1;

    // The initial value of the last_index field on a new JSRegExp instance.
    pub const kInitialLastIndexValue: i32 = 0;

    #[inline]
    pub unsafe fn Size() -> i32 { Self::kSize }

    // Descriptor array index to important methods in the prototype.
    pub const kExecFunctionDescriptorIndex: i32 = 1;

    pub const kSymbolMatchFunctionDescriptorIndex: i32 = 15;

    pub const kSymbolMatchAllFunctionDescriptorIndex: i32 = 16;

    pub const kSymbolReplaceFunctionDescriptorIndex: i32 = 17;

    pub const kSymbolSearchFunctionDescriptorIndex: i32 = 18;

    pub const kSymbolSplitFunctionDescriptorIndex: i32 = 19;

    // The uninitialized value for a regexp code object.
    pub const kUninitializedValue: i32 = -1;

    // If the backtrack limit is set to this marker value, no limit is applied.
    pub const kNoBacktrackLimit: u32 = 0;

    // The heuristic value for the length of the subject string for which we
    // tier-up to the compiler immediately, instead of using the interpreter.
    pub const kTierUpForSubjectLengthValue: i32 = 1000;

    pub const kHeaderSize: i32 = size_of::<Self>() as i32;

    pub const kLastIndexOffset: i32 = Self::kHeaderSize;

    pub const kSize: i32 = Self::kHeaderSize + Self::kInObjectFieldCount * kTaggedSize;
}

#[inline]
pub unsafe fn op_or(lhs: JSRegExp_Flag, rhs: JSRegExp_Flag) -> base_Flags_Flag_u32_bca5a {
    crate::src::copies::base::flags::op_or(base_Flags_Flag_u32_bca5a::new_Flag(lhs), rhs)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpData {
    pub base: ExposedTrustedObject,
    pub type_tag_: TaggedMember_Smi,
    pub original_source_: TaggedMember_String_,
    pub escaped_source_: TaggedMember_String_,
    pub flags_: TaggedMember_Smi,
    pub wrapper_: TaggedMember_RegExpDataWrapper,
    pub quick_check_mask_: u32,
    pub quick_check_value_: u32,
    // One bit per latin-1 character.  Set means no match can begin with that
    // character; clear means "maybe".
    //
    // TODO(jgruber): Move the quick-check fields down to IrRegExpData.  Only
    // Irregexp ever fills them in, so ATOM data pays 40 bytes for nothing.
    // EXPERIMENTAL data is already an IrRegExpData, but shares the exec path's
    // check with IRREGEXP and does not fill the fields in either, so the fields
    // stay dead there whichever class they live on.
    pub quick_check_reject_bitset_: [u32; 8],
    pub internal_flags_: u32,
}

pub type RegExpData_Type = u8;
pub mod reg_exp_data_type {
    pub const ATOM: u8 = 0;
    pub const IRREGEXP: u8 = 1;
    pub const EXPERIMENTAL: u8 = 2;
}

impl RegExpData {
    // The first-character bitset covers the latin-1 range, one bit per character.
    pub const kQuickCheckBitsetChars: i32 = 256;

    pub const kQuickCheckBitsetBitsPerWord: i32 = 32;

    pub const kQuickCheckBitsetWords: i32 = Self::kQuickCheckBitsetChars / Self::kQuickCheckBitsetBitsPerWord;

    // Where |c| lives in the bitset: which word to load, and which bit to test
    // in it.  For 'a' (97) that is word 3, bit 1.
    #[inline]
    pub unsafe fn QuickCheckBitsetBit(c: u8) -> pair_i32_u32 {
        pair_i32_u32::new_i32_u32_0(
            c as i32 / Self::kQuickCheckBitsetBitsPerWord,
            1u32.wrapping_shl((c as i32 % Self::kQuickCheckBitsetBitsPerWord) as u32),
        )
    }
}

// Flags not exposed to JS, stored separately from flags_ above.
// TODO(jgruber): Merge these into flags_, which has spare bits.
pub type RegExpData_InternalFlag = u32;
impl RegExpData {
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
    pub data_: TrustedPointerMember_RegExpData_7_7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomRegExpData {
    pub base: RegExpData,
    pub pattern_: TaggedMember_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IrRegExpData {
    pub base: RegExpData,
    pub latin1_bytecode_: TaggedMember_TrustedByteArray_f465,
    pub uc16_bytecode_: TaggedMember_TrustedByteArray_f465,
    pub capture_name_map_: TaggedMember_7b52,
    pub latin1_code_: CodePointerMember,
    pub uc16_code_: CodePointerMember,
    pub max_register_count_: TaggedMember_Smi,
    pub capture_count_: TaggedMember_Smi,
    pub ticks_until_tier_up_: TaggedMember_Smi,
    pub backtrack_limit_: TaggedMember_Smi,
    pub bit_field_: SmiBitFieldMember_Bits,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IrRegExpData_Bits {
    pub base: internal_BitFieldGroup_Bits_u32_8de45,
}

impl IrRegExpData_Bits {
    #[inline]
    pub unsafe fn new_u32(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Bits_u32_8de45::new_u32(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: internal_BitFieldGroup_Bits_u32_8de45::new() } }

    #[inline]
    pub unsafe fn with_can_be_zero_length(self, value: bool) -> Self { self.base.with_BitField_bool_0_1(value) }

    #[inline]
    pub unsafe fn with_is_linear_executable(self, value: bool) -> Self { self.base.with_BitField_bool_1_1(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRegExpResult {
    pub base: JSArray,
}

impl JSRegExpResult {
    // Slot indices of the in-object properties, relative to JSArray::kHeaderSize.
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
    // Additional in-object property past JSRegExpResult's fields.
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

    // Descriptor index of groups.
    pub const kGroupsDescriptorIndex: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRegExpConstructor {
    pub base: JSFunctionWithPrototype,
}
