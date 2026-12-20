// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/json/json-stringifier.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_maybe::{Maybe, kNullMaybe};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__hash_table::__Cr_op_ne_T_T_abc4b;
use crate::lib::__math::traits::{isinf_f64, isnan_f64};
use crate::lib::__optional::optional::{
    __Cr___optional_destruct_base_48189, __Cr___optional_move_base_b371d, __Cr_optional_695cf,
    __optional_move_base_Zone_0, __optional_storage_base_Zone, optional_FastJsonStringifier_u16,
    optional_ZoneList_Vector_u16, optional_ZoneList_Vector_u8,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_pair_Handle_Object_Handle_Object;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::functional::overload::{
    Overload_Lambda_Lambda_2a24, Overload_Lambda_Lambda_6b78, Overload_Lambda_Lambda_Lambda,
};
use crate::lib::unordered_set::unordered_set_usize;
use crate::opaque::{AllowAllocationTag, HeapObjectSizeTag};
use crate::src::base::bounds::{base_IsInRange_T_T_T_20_87e67, base_IsInRange_T_T_T_20_971a3};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::RoundUp_usize;
use crate::src::base::memory::base_ReadUnalignedValue_usize_28_77a81;
use crate::src::base::small_vector::{SmallVector_ContinuationRecord_16, base_kInlineSize_d7631};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{
    OneByteVector_usize, base_ArrayVector_T_243_ac2ff, base_VectorOf_T_256_260ef, base_Vector_02473, base_Vector_d161b,
};
use crate::src::builtins::builtins::Builtin;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    AllocationHint, allocation_type, kBitsPerByte, kMaxUInt32, kStartAtReceiver, kTaggedSize, kThrowOnError,
    new_js_object_type,
};
use crate::src::common::message_template::message_template;
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::copies::base::logging::{CmpLTImpl_u16_i32, CmpLTImpl_u8_i32};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::protectors::Protectors;
use crate::src::execution::stack_guard::{StackGuard, stack_guard_interrupt_level};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, handle_Object, internal_direct_handle_T_Isolate_ptr_140_6c2a3,
    internal_handle_T_Isolate_ptr_72_3c72b, internal_handle_T_Isolate_ptr_72_a2e4f,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, indirect_handle_String_};
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::{FactoryBase, number_cache_mode};
use crate::src::heap::gc_callbacks::GCCallbacksInSafepoint;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::numbers::conversions::{
    DoubleToRadixStringView, DoubleToStringView, DoubleToUint32, IntToStringView, kDoubleToRadixMaxChars,
};
use crate::src::objects::casting::{
    Cast_Smi_Object_Tagged, TryCast_SharedFunctionInfo_JSAny_Handle, internal_Cast_T_SourceLocation_520_16ead,
    internal_Cast_T_SourceLocation_520_7b03b, internal_Cast_T_SourceLocation_520_9973d,
    internal_Cast_T_SourceLocation_520_a53cd, internal_Cast_T_SourceLocation_520_bf315,
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_Cast_Tagged_Object_SourceLocation_520_4a3b5,
};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::Context;
use crate::src::objects::descriptor_array::{
    DescriptorArray, DescriptorArray_FastIterableState, descriptor_array_fast_iterable_state,
};
use crate::src::objects::elements_kind::{
    HOLEY_DOUBLE_ELEMENTS, HOLEY_ELEMENTS, HOLEY_SMI_ELEMENTS, PACKED_DOUBLE_ELEMENTS, PACKED_ELEMENTS,
    PACKED_SMI_ELEMENTS,
};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object, TaggedArrayBase_ebc1};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, IsBigInt, IsExternalString_Tagged_HeapObject, IsJSArray, IsJSFunction, IsJSObject, IsJSObjectExact,
    IsJSPrimitiveWrapper, IsJSReceiver, IsString, IsString_Tagged_HeapObject, IsSymbol, IsSymbol_Tagged_HeapObject,
};
use crate::src::objects::instance_type::{
    IsBigInt_InstanceType, IsJSProxy_InstanceType, IsJSReceiver_InstanceType, IsString_InstanceType,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_raw_json::JSRawJson;
use crate::src::objects::keys::{KeyAccumulator, get_keys_conversion, key_collection_mode};
use crate::src::objects::literal_objects::PrototypeSharedClosureInfo;
use crate::src::objects::lookup::LookupIterator;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::{IsNumber, IsSmi_Tagged_Object};
use crate::src::objects::objects::{IsCallable, IsCallable_Tagged_HeapObject, IsCustomElementsReceiverMap, Object};
use crate::src::objects::oddball::{IsBoolean, Oddball, Undefined};
use crate::src::objects::oddball_predicates::{IsExceptionHole, IsTheHole, IsTrue, IsUndefined};
use crate::src::objects::ordered_hash_table::OrderedHashSet;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{
    ENUMERABLE_STRINGS, NONE, PropertyDetails, property_cell_type, property_location,
};
use crate::src::objects::prototype::PrototypeIterator;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::MemsetTagged;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    ConsString, ExternalOneByteString, ExternalTwoByteString, InternalizedString, SeqOneByteString, SeqTwoByteString,
    SlicedString, String_, String__Encoding, ThinString,
};
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, Tagged_Smi, internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::TaggedField_JSAny;
use crate::src::objects::union::{JSAny, Union_Smi_HeapNumber_64fc};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::utils::allocation::{NewArray, internal_DeleteArray_T_63_f1433};
use crate::src::utils::memcopy::{
    CopyChars_u16_u16, CopyChars_u16_u8, CopyChars_u8_u8, internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9,
};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_list::ZoneList;
use crate::third_party::highway::src::hwy::ops::generic_ops::{
    Eq_Vec128_u16_8, Eq_Vec128_u8_16, Lt_Vec128_u16_8, Lt_Vec128_u8_16,
};
use crate::third_party::highway::src::hwy::ops::shared::Simd;
use crate::third_party::highway::src::hwy::ops::x86_128::{
    AllFalse_Simd_u16_8_0, AllFalse_Simd_u8_16_0, And, FindKnownFirstTrue_Simd_u16_8_0,
    FindKnownFirstTrue_Simd_u8_16_0, LoadU, Or_1978, Set_Simd_u16_8_0, Set_Simd_u8_16_0,
};

pub static kJsonStringifierZoneName: rt::Const<[i8; 22]> = rt::Const::new(rt::chars(b"json-stringifier-zone"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStringifier {
    pub isolate_: *mut Isolate,
    pub encoding_: String__Encoding,
    pub property_list_: Handle<FixedArray>,
    pub replacer_function_: Handle<JSReceiver>,
    pub one_byte_ptr_: *mut u8,
    pub gap_: *mut u16,
    pub two_byte_ptr_: *mut u16,
    pub part_ptr_: *mut rt::c_void,
    pub indent_: i32,
    pub part_length_: usize,
    pub current_index_: usize,
    pub stack_nesting_level_: i32,
    pub overflowed_: bool,
    pub need_stack_: bool,
    pub stack_: vector_pair_Handle_Object_Handle_Object,
    pub key_cache_: JsonStringifier_SimplePropertyKeyCache,
    pub one_byte_array_: [u8; JsonStringifier::kInitialPartLength],
}

impl rt::Destroy for JsonStringifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonStringifier) { JsonStringifier::dtor(this) }
}

impl JsonStringifier {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).one_byte_ptr_ != &raw mut (*this).one_byte_array_ as *mut u8 {
            if !(*this).one_byte_ptr_.is_null() {
                rt::operator_delete((*this).one_byte_ptr_ as *mut rt::c_void);
            }
        }
        if !(*this).two_byte_ptr_.is_null() {
            if !(*this).two_byte_ptr_.is_null() {
                rt::operator_delete((*this).two_byte_ptr_ as *mut rt::c_void);
            }
        }
        internal_DeleteArray_T_63_f1433::<u16>((*this).gap_);
        JsonStringifier_SimplePropertyKeyCache::dtor(&raw mut (*this).key_cache_);
        vector_pair_Handle_Object_Handle_Object::__Cr_dtor_6810b(&raw mut (*this).stack_);
    }
}

pub type JsonStringifier_Result_ = u32;
impl JsonStringifier {
    pub const UNCHANGED: JsonStringifier_Result_ = 0;
    pub const SUCCESS: JsonStringifier_Result_ = 1;
    pub const EXCEPTION: JsonStringifier_Result_ = 2;
    pub const NEED_STACK: JsonStringifier_Result_ = 3;

    /// Entry point to serialize the object.
    #[inline(always)]
    pub unsafe fn SerializeObject(this: *mut Self, obj: Handle<JSAny>) -> JsonStringifier_Result_ {
        Self::Serialize__0(
            this,
            obj,
            false,
            Handle::<Object>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_empty_string_2ea47(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
        )
    }

    /// Serialize an array element.
    /// The index may serve as argument for the toJSON function.
    #[inline(always)]
    pub unsafe fn SerializeElement(
        this: *mut Self,
        isolate: *mut Isolate,
        object: Handle<JSAny>,
        i: i32,
    ) -> JsonStringifier_Result_ {
        Self::Serialize__0(
            this,
            object,
            false,
            Handle::<Object>::new_Tagged_Object_Isolate_ptr(
                Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(i).base),
                isolate,
            ),
        )
    }

    /// Serialize an object property.
    /// The key may or may not be serialized depending on the property.
    /// The key may also serve as argument for the toJSON function.
    #[inline(always)]
    pub unsafe fn SerializeProperty(
        this: *mut Self,
        object: Handle<JSAny>,
        deferred_comma: bool,
        deferred_key: Handle<String_>,
    ) -> JsonStringifier_Result_ {
        Self::Serialize__1(this, object, deferred_comma, Handle::<Object>::new_T_172::<String_>(deferred_key))
    }

    #[inline(always)]
    pub unsafe fn Append<DestChar: Copy>(this: *mut Self, c: i8) {
        if size_of::<DestChar>() == 1 {
            *(*this).one_byte_ptr_.add({
                let v_1 = (*this).current_index_;
                (*this).current_index_ = v_1.wrapping_add(1);
                v_1
            }) = c as u8;
        } else {
            // Make sure to use unsigned extension even when SrcChar == char.
            *(*this).two_byte_ptr_.add({
                let v_2 = (*this).current_index_;
                (*this).current_index_ = v_2.wrapping_add(1);
                v_2
            }) = c as u8 as u16;
        }
        if (*this).current_index_ == (*this).part_length_ {
            Self::Extend(this);
        }
    }

    #[inline(always)]
    pub unsafe fn Append_u8<DestChar: Copy>(this: *mut Self, c: u8) {
        if size_of::<DestChar>() == 1 {
            *(*this).one_byte_ptr_.add({
                let v_1 = (*this).current_index_;
                (*this).current_index_ = v_1.wrapping_add(1);
                v_1
            }) = c;
        } else {
            // Make sure to use unsigned extension even when SrcChar == char.
            *(*this).two_byte_ptr_.add({
                let v_2 = (*this).current_index_;
                (*this).current_index_ = v_2.wrapping_add(1);
                v_2
            }) = c as u16;
        }
        if (*this).current_index_ == (*this).part_length_ {
            Self::Extend(this);
        }
    }

    #[inline(always)]
    pub unsafe fn Append_u16<DestChar: Copy>(this: *mut Self, c: u16) {
        if size_of::<DestChar>() == 1 {
            *(*this).one_byte_ptr_.add({
                let v_1 = (*this).current_index_;
                (*this).current_index_ = v_1.wrapping_add(1);
                v_1
            }) = c as u8;
        } else {
            // Make sure to use unsigned extension even when SrcChar == char.
            *(*this).two_byte_ptr_.add({
                let v_2 = (*this).current_index_;
                (*this).current_index_ = v_2.wrapping_add(1);
                v_2
            }) = c;
        }
        if (*this).current_index_ == (*this).part_length_ {
            Self::Extend(this);
        }
    }

    #[inline(always)]
    pub unsafe fn AppendCStringLiteral<const N: usize>(this: *mut Self, literal: *const [i8; N]) {
        // Note that the literal contains the zero char.
        let length: usize = N - 1;
        if length == 1 {
            Self::AppendCharacter(this, (*literal)[0] as u8);
            return;
        }
        if (*this).encoding_ == String_::ONE_BYTE_ENCODING && Self::CurrentPartCanFit(this, N) {
            let chars = literal as *const u8;
            CopyChars_u8_u8((*this).one_byte_ptr_.add((*this).current_index_), chars, length);
            (*this).current_index_ = (*this).current_index_.wrapping_add(length);
            if (*this).current_index_ == (*this).part_length_ {
                Self::Extend(this);
            }
            return;
        }
        Self::AppendCString_i8(this, literal as *const i8);
    }

    #[inline(always)]
    pub unsafe fn AppendCharacter(this: *mut Self, c: u8) {
        if (*this).encoding_ == String_::ONE_BYTE_ENCODING {
            Self::Append_u8::<u8>(this, c);
        } else {
            Self::Append_u8::<u16>(this, c);
        }
    }

    #[inline(always)]
    pub unsafe fn AppendCString_i8(this: *mut Self, mut s: *const i8) {
        if (*this).encoding_ == String_::ONE_BYTE_ENCODING {
            while *s != 0 {
                Self::Append::<u8>(this, *s);
                s = s.add(1);
            }
        } else {
            while *s != 0 {
                Self::Append::<u16>(this, *s);
                s = s.add(1);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn AppendCString_u16(this: *mut Self, mut s: *const u16) {
        if (*this).encoding_ == String_::ONE_BYTE_ENCODING {
            while *s != 0 {
                Self::Append_u16::<u8>(this, *s);
                s = s.add(1);
            }
        } else {
            while *s != 0 {
                Self::Append_u16::<u16>(this, *s);
                s = s.add(1);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn AppendString_i8(this: *mut Self, s: basic_string_view<i8, char_traits_i8>) {
        if (*this).encoding_ == String_::ONE_BYTE_ENCODING {
            for c in rt::values(s.begin().__i_, s.end().__i_) {
                Self::Append::<u8>(this, c);
            }
        } else {
            for c in rt::values(s.begin().__i_, s.end().__i_) {
                Self::Append::<u16>(this, c);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn CurrentPartCanFit(this: *mut Self, length: usize) -> bool {
        (*this).part_length_.wrapping_sub((*this).current_index_) > length
    }

    /// We make a rough estimate to find out if the current string can be
    /// serialized without allocating a new string part. The worst case length of
    /// an escaped character is 6. Shifting the remaining string length left by 3
    /// is a more pessimistic estimate, but faster to calculate.
    #[inline(always)]
    pub unsafe fn EscapedLengthIfCurrentPartFits(this: *mut Self, length: usize) -> bool {
        if length > Self::kMaxPartLength {
            return false;
        }
        // This shift will not overflow because length is already less than the
        // maximum part length.
        Self::CurrentPartCanFit(this, length << 3)
    }

    #[inline]
    pub unsafe fn AppendStringByCopy(
        this: *mut Self,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        length: usize,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        if (*this).encoding_ == String_::ONE_BYTE_ENCODING {
            if String_::IsOneByteRepresentationUnderneath(string) {
                CopyChars_u8_u8(
                    (*this).one_byte_ptr_.add((*this).current_index_),
                    String_::GetCharVector_u8(string.op_arrow(), no_gc).begin(),
                    length,
                );
            } else {
                Self::ChangeEncoding(this);
                CopyChars_u16_u16(
                    (*this).two_byte_ptr_.add((*this).current_index_),
                    String_::GetCharVector_u16(string.op_arrow(), no_gc).begin(),
                    length,
                );
            }
        } else if String_::IsOneByteRepresentationUnderneath(string) {
            internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(
                (*this).two_byte_ptr_.add((*this).current_index_),
                String_::GetCharVector_u8(string.op_arrow(), no_gc).begin(),
                length,
            );
        } else {
            CopyChars_u16_u16(
                (*this).two_byte_ptr_.add((*this).current_index_),
                String_::GetCharVector_u16(string.op_arrow(), no_gc).begin(),
                length,
            );
        }
        (*this).current_index_ = (*this).current_index_.wrapping_add(length);
    }

    #[inline(never)]
    pub unsafe fn AppendString(this: *mut Self, string_handle: Handle<String_>) {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let string = string_handle.internal_op_deref_const_a21ff();
        let representation_ok = (*this).encoding_ == String_::TWO_BYTE_ENCODING
            || (String_::IsFlat(string.op_arrow()) && String_::IsOneByteRepresentationUnderneath(string));
        if representation_ok {
            let length = String_::length(string.op_arrow()) as usize;
            while !Self::CurrentPartCanFit(this, length.wrapping_add(1)) {
                Self::Extend(this);
                if (*this).overflowed_ {
                    return;
                }
            }
            Self::AppendStringByCopy(this, string, length, &raw const no_gc);
            return;
        }
        Self::SerializeString_1(this, string_handle);
    }

    #[inline]
    pub unsafe fn AppendSubstringByCopy_u8(this: *mut Self, src: *const u8, count: usize) {
        if (*this).encoding_ == String_::ONE_BYTE_ENCODING {
            if size_of::<u8>() == 1 {
                CopyChars_u8_u8((*this).one_byte_ptr_.add((*this).current_index_), src, count);
            } else {
                Self::ChangeEncoding(this);
                internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(
                    (*this).two_byte_ptr_.add((*this).current_index_),
                    src,
                    count,
                );
            }
        } else {
            internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(
                (*this).two_byte_ptr_.add((*this).current_index_),
                src,
                count,
            );
        }
        (*this).current_index_ = (*this).current_index_.wrapping_add(count);
    }

    #[inline]
    pub unsafe fn AppendSubstringByCopy_u16(this: *mut Self, src: *const u16, count: usize) {
        if (*this).encoding_ == String_::ONE_BYTE_ENCODING {
            if size_of::<u16>() == 1 {
                CopyChars_u16_u8((*this).one_byte_ptr_.add((*this).current_index_), src, count);
            } else {
                Self::ChangeEncoding(this);
                CopyChars_u16_u16((*this).two_byte_ptr_.add((*this).current_index_), src, count);
            }
        } else {
            CopyChars_u16_u16((*this).two_byte_ptr_.add((*this).current_index_), src, count);
        }
        (*this).current_index_ = (*this).current_index_.wrapping_add(count);
    }

    #[inline(never)]
    pub unsafe fn AppendSubstring_u8(this: *mut Self, src: *const u8, from: usize, to: usize) {
        if from == to {
            return;
        }
        let count = to.wrapping_sub(from);
        while !Self::CurrentPartCanFit(this, count.wrapping_add(1)) {
            Self::Extend(this);
            if (*this).overflowed_ {
                return;
            }
        }
        Self::AppendSubstringByCopy_u8(this, src.add(from), count);
    }

    #[inline(never)]
    pub unsafe fn AppendSubstring_u16(this: *mut Self, src: *const u16, from: usize, to: usize) {
        if from == to {
            return;
        }
        let count = to.wrapping_sub(from);
        while !Self::CurrentPartCanFit(this, count.wrapping_add(1)) {
            Self::Extend(this);
            if (*this).overflowed_ {
                return;
            }
        }
        Self::AppendSubstringByCopy_u16(this, src.add(from), count);
    }

    #[inline(always)]
    pub unsafe fn SerializeHeapNumber(this: *mut Self, object: DirectHandle<HeapNumber>) -> JsonStringifier_Result_ {
        Self::SerializeDouble(this, HeapNumber::value(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStringifier_NoExtendBuilder<DestChar> {
    pub current_index_: *mut usize,
    pub start_: *mut DestChar,
    pub cursor_: *mut DestChar,
}

impl<DestChar: Copy> rt::Destroy for JsonStringifier_NoExtendBuilder<DestChar> {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonStringifier_NoExtendBuilder<DestChar>) {
        JsonStringifier_NoExtendBuilder::<DestChar>::dtor(this)
    }
}

impl<DestChar: Copy> JsonStringifier_NoExtendBuilder<DestChar> {
    #[inline]
    pub unsafe fn new(start: *mut DestChar, current_index: *mut usize) -> Self {
        Self { current_index_: current_index, start_: start, cursor_: start }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(*this).current_index_ =
            (*(*this).current_index_).wrapping_add(rt::ptr_diff((*this).cursor_, (*this).start_) as usize);
    }

    #[inline(always)]
    pub unsafe fn Append(this: *mut Self, c: DestChar) {
        let v_1 = (*this).cursor_;
        (*this).cursor_ = v_1.add(1);
        *v_1 = c;
    }
}

impl JsonStringifier_NoExtendBuilder<u8> {
    #[inline(always)]
    pub unsafe fn internal_AppendCString_i8_ptr_ae7b3(this: *mut Self, s: *const i8) {
        let mut u = s as *const u8;
        while *u != 0 {
            Self::Append(this, *u);
            u = u.add(1);
        }
    }

    #[inline(always)]
    pub unsafe fn internal_AppendString_string_view_d8f75(
        this: *mut Self,
        str_: basic_string_view<i8, char_traits_i8>,
    ) {
        Self::internal_AppendChars_Vector_const_u8_usize_db62c(
            this,
            base_Vector_d161b::<u8>::new_T_usize(str_.data() as *const u8, str_.length()),
            str_.length(),
        );
    }

    /// Appends all of the chars from the provided span, but only increases the
    /// cursor by `length`. This allows oversizing the span to the nearest
    /// convenient multiple, allowing CopyChars to run slightly faster.
    #[inline(always)]
    pub unsafe fn internal_AppendChars_Vector_const_u8_usize_db62c(
        this: *mut Self,
        chars: base_Vector_d161b<u8>,
        length: usize,
    ) {
        CopyChars_u8_u8((*this).cursor_, chars.begin(), chars.size());
        (*this).cursor_ = (*this).cursor_.add(length);
    }

    #[inline(always)]
    pub unsafe fn internal_AppendSubstring_u8_u8_ptr_usize_usize_315_94b6e(
        this: *mut Self,
        src: *const u8,
        from: usize,
        to: usize,
    ) {
        if from == to {
            return;
        }
        let count = to.wrapping_sub(from);
        CopyChars_u8_u8((*this).cursor_, src.add(from), count);
        (*this).cursor_ = (*this).cursor_.add(count);
    }
}

impl JsonStringifier_NoExtendBuilder<u16> {
    #[inline(always)]
    pub unsafe fn internal_AppendCString_i8_ptr_cc7b2(this: *mut Self, s: *const i8) {
        let mut u = s as *const u8;
        while *u != 0 {
            Self::Append(this, *u as u16);
            u = u.add(1);
        }
    }

    #[inline(always)]
    pub unsafe fn internal_AppendString_string_view_e72a1(
        this: *mut Self,
        str_: basic_string_view<i8, char_traits_i8>,
    ) {
        Self::internal_AppendChars_Vector_const_u8_usize_2c7dc(
            this,
            base_Vector_d161b::<u8>::new_T_usize(str_.data() as *const u8, str_.length()),
            str_.length(),
        );
    }

    #[inline(always)]
    pub unsafe fn internal_AppendChars_Vector_const_u8_usize_2c7dc(
        this: *mut Self,
        chars: base_Vector_d161b<u8>,
        length: usize,
    ) {
        internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9((*this).cursor_, chars.begin(), chars.size());
        (*this).cursor_ = (*this).cursor_.add(length);
    }

    #[inline(always)]
    pub unsafe fn internal_AppendSubstring_u8_u8_ptr_usize_usize_315_47454(
        this: *mut Self,
        src: *const u8,
        from: usize,
        to: usize,
    ) {
        if from == to {
            return;
        }
        let count = to.wrapping_sub(from);
        internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9((*this).cursor_, src.add(from), count);
        (*this).cursor_ = (*this).cursor_.add(count);
    }

    #[inline(always)]
    pub unsafe fn AppendSubstring_u16(this: *mut Self, src: *const u16, from: usize, to: usize) {
        if from == to {
            return;
        }
        let count = to.wrapping_sub(from);
        CopyChars_u16_u16((*this).cursor_, src.add(from), count);
        (*this).cursor_ = (*this).cursor_.add(count);
    }
}

/// A cache of recently seen property keys which were simple. Simple means:
///
/// - Internalized, sequential, one-byte string
/// - Contains no characters which need escaping
///
/// This can be helpful because it's common for JSON to have lists of similar
/// objects. Since property keys are internalized, we will see identical key
/// pointers again and again, and we can use a fast path to copy those keys to
/// the output. However, strings can be externalized any time JS runs, so the
/// caller is responsible for checking whether a string is still the expected
/// type. This cache is cleared on GC, since the GC could move those strings.
/// Using Handles for the cache has been tried, but is too expensive to set up
/// when JSON.stringify is called for tiny inputs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStringifier_SimplePropertyKeyCache {
    pub isolate_: *mut Isolate,
    pub keys_: [u32; JsonStringifier_SimplePropertyKeyCache::kSize],
}

impl JsonStringifier_SimplePropertyKeyCache {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        Self::Clear(this);
        LocalHeap::AddGCEpilogueCallback(
            Isolate::main_thread_local_heap(isolate),
            Some(Self::UpdatePointersCallback),
            this as *mut rt::c_void,
            GCCallbacksInSafepoint::kAll,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LocalHeap::RemoveGCEpilogueCallback(
            Isolate::main_thread_local_heap((*this).isolate_),
            Some(Self::UpdatePointersCallback),
            this as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn TryInsert(this: *mut Self, string: internal_Tagged_c3d49<String_, Tagged_HeapObject>) {
        let roots = ReadOnlyRoots::new_Isolate_ptr((*this).isolate_);
        if HeapObject::map(string.op_arrow() as *const HeapObject)
            .base
            .base
            .op_eq::<1>(roots.internalized_one_byte_string_map().base.base.base)
        {
            *(&raw mut (*this).keys_ as *mut u32).add(Self::GetIndex(this, string)) = Self::MaybeCompress(this, string);
        }
    }

    #[inline]
    pub unsafe fn Contains(this: *mut Self, string: internal_Tagged_c3d49<String_, Tagged_HeapObject>) -> bool {
        *(&raw mut (*this).keys_ as *mut u32).add(Self::GetIndex(this, string)) == Self::MaybeCompress(this, string)
    }

    #[inline]
    pub unsafe fn GetIndex(this: *mut Self, string: internal_Tagged_c3d49<String_, Tagged_HeapObject>) -> usize {
        // Short strings are 16 bytes long in pointer-compression builds, so the
        // lower four bits of the pointer may not provide much entropy.
        (string.base.base.ptr() >> 4) & Self::kIndexMask
    }

    #[inline]
    pub unsafe fn MaybeCompress(this: *mut Self, string: internal_Tagged_c3d49<String_, Tagged_HeapObject>) -> u32 {
        V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(string.base.base.ptr())
    }

    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        MemsetTagged(
            &raw mut (*this).keys_ as *mut u32,
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Smi::zero()),
            Self::kSize,
        );
    }

    #[inline]
    pub unsafe fn UpdatePointersCallback(cache: *mut rt::c_void) { Self::Clear(cache as *mut Self); }

    pub const kSizeBits: usize = 6;

    pub const kSize: usize = (1i32 << Self::kSizeBits) as usize;

    pub const kIndexMask: usize = Self::kSize - 1;
}

impl JsonStringifier {
    #[inline(always)]
    pub unsafe fn Indent(this: *mut Self) { (*this).indent_ = (*this).indent_.wrapping_add(1); }

    #[inline(always)]
    pub unsafe fn Unindent(this: *mut Self) { (*this).indent_ = (*this).indent_.wrapping_sub(1); }

    /// The prefix and postfix count do NOT include the starting and
    /// closing lines of the error message.
    pub const kCircularErrorMessagePrefixCount: i32 = 2;

    pub const kCircularErrorMessagePostfixCount: i32 = 1;

    pub const kInitialPartLength: usize = 2048;

    pub const kMaxPartLength: usize = 16 * 1024;

    pub const kPartLengthGrowthFactor: usize = 2;

    #[inline]
    pub unsafe fn factory(this: *mut Self) -> *mut Factory { Isolate::factory((*this).isolate_) }
}

pub const kJsonEscapeTableEntrySize: i32 = 8;

/// Translation table to escape Latin1 characters.
/// Table entries start at a multiple of 8 and are null-terminated.
pub static JsonEscapeTable: rt::Const<*const i8> = rt::Const::new(b"\\u0000\0 \\u0001\0 \\u0002\0 \\u0003\0 \\u0004\0 \\u0005\0 \\u0006\0 \\u0007\0 \\b\0     \\t\0     \\n\0     \\u000b\0 \\f\0     \\r\0     \\u000e\0 \\u000f\0 \\u0010\0 \\u0011\0 \\u0012\0 \\u0013\0 \\u0014\0 \\u0015\0 \\u0016\0 \\u0017\0 \\u0018\0 \\u0019\0 \\u001a\0 \\u001b\0 \\u001c\0 \\u001d\0 \\u001e\0 \\u001f\0  \0      !\0      \\\"\0     #\0      $\0      %\0      &\0      '\0      (\0      )\0      *\0      +\0      ,\0      -\0      .\0      /\0      0\0      1\0      2\0      3\0      4\0      5\0      6\0      7\0      8\0      9\0      :\0      ;\0      <\0      =\0      >\0      ?\0      @\0      A\0      B\0      C\0      D\0      E\0      F\0      G\0      H\0      I\0      J\0      K\0      L\0      M\0      N\0      O\0      P\0      Q\0      R\0      S\0      T\0      U\0      V\0      W\0      X\0      Y\0      Z\0      [\0      \\\\\0     ]\0      ^\0      _\0      \0".as_ptr() as *const i8);

/// LINT.IfChange(StringDoesNotContainEscapeCharacters)
pub static JsonDoNotEscapeFlagTable: rt::Const<[bool; 256]> = rt::Const::new([
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    true, true, false, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, false, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
]);

#[inline]
pub unsafe fn DoNotEscape_u8(c: u8) -> bool {
    // https://tc39.es/ecma262/#table-json-single-character-escapes
    *(JsonDoNotEscapeFlagTable.p() as *const bool).offset(c as isize)
}

#[inline]
pub unsafe fn DoNotEscape_u16(c: u16) -> bool {
    // https://tc39.es/ecma262/#table-json-single-character-escapes
    (c >= 0x20 && c <= 0x21) || (c >= 0x23 && c != 0x5C && (c < 0xD800 || c > 0xDFFF))
}

/// Checks if characters need escaping in a packed input.
#[inline]
pub unsafe fn NeedsEscape_u8_u32(input: u32) -> bool {
    let mask_0x01: u32 = u32::MAX / u8::MAX as u32;
    let mask_0x20: u32 = u32::MAX / u8::MAX as u32 * 0x20;
    let mask_0x22: u32 = u32::MAX / u8::MAX as u32 * 0x22;
    let mask_0x5c: u32 = u32::MAX / u8::MAX as u32 * 0x5c;
    let mask_msb: u32 = (u32::MAX / u8::MAX as u32) << (size_of::<u8>() * kBitsPerByte as usize - 1);
    // Escape control characters (< 0x20).
    let has_lt_0x20 = input.wrapping_sub(mask_0x20);
    // Escape double quotation mark (0x22).
    let has_0x22 = (input ^ mask_0x22).wrapping_sub(mask_0x01);
    // Escape backslash (0x5C).
    let has_0x5c = (input ^ mask_0x5c).wrapping_sub(mask_0x01);
    // Chars with MSB set don't match ASCII escape characters.
    let result_mask = !input & mask_msb;
    let result = (has_lt_0x20 | has_0x22 | has_0x5c) & result_mask;
    result != 0
}

#[inline]
pub unsafe fn NeedsEscape_u16_usize(input: usize) -> bool {
    let mask_0x01: usize = usize::MAX / u16::MAX as usize;
    let mask_0x20: usize = usize::MAX / u16::MAX as usize * 0x20;
    let mask_0x22: usize = usize::MAX / u16::MAX as usize * 0x22;
    let mask_0x5c: usize = usize::MAX / u16::MAX as usize * 0x5c;
    let mask_msb: usize = (usize::MAX / u16::MAX as usize) << (size_of::<u16>() * kBitsPerByte as usize - 1);
    // Escape control characters (< 0x20).
    let has_lt_0x20 = input.wrapping_sub(mask_0x20);
    // Escape double quotation mark (0x22).
    let has_0x22 = (input ^ mask_0x22).wrapping_sub(mask_0x01);
    // Escape backslash (0x5C).
    let has_0x5c = (input ^ mask_0x5c).wrapping_sub(mask_0x01);
    // Chars with MSB set don't match ASCII escape characters.
    let result_mask = !input & mask_msb;
    let mut result = (has_lt_0x20 | has_0x22 | has_0x5c) & result_mask;
    // Escape UTF-16 surrogates (0xD800 <= c <= 0xDFFF).
    let mask_0xd800: usize = usize::MAX / u16::MAX as usize * 0xd800;
    let mask_0xf800: usize = usize::MAX / u16::MAX as usize * 0xf800;
    let has_surrogate = ((input & mask_0xf800) ^ mask_0xd800).wrapping_sub(mask_0x01) & input & mask_msb;
    result |= has_surrogate;
    result != 0
}

// LINT.ThenChange(/src/objects/string.cc:StringDoesNotContainEscapeCharacters)

pub unsafe fn DoNotEscape_u8_u8_ptr(
    chars: *const u8,
    length: usize,
    no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) -> bool {
    let mut no_escape = true;
    let mut i: usize = 0;
    while i.wrapping_add(size_of::<u32>() - 1) < length {
        let packed = base_ReadUnalignedValue_usize_28_77a81::<u32>(chars.add(i) as usize);
        if NeedsEscape_u8_u32(packed) {
            break;
        }
        i = i.wrapping_add(DoNotEscape_u8_stride);
    }
    while i < length {
        no_escape = no_escape && DoNotEscape_u8(*chars.add(i));
        i = i.wrapping_add(1);
    }
    no_escape
}

pub const DoNotEscape_u8_stride: usize = size_of::<u32>();

pub unsafe fn IsFastKey(
    key: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) -> bool {
    let mut length = String_::length(key.op_arrow());
    let kExtraLength: i32 = 4; // optional comma + 2x double quote + colon
    if length.wrapping_add(kExtraLength as u32) > String_::kMaxLength {
        return false;
    }
    String_::DispatchToSpecificType_Overload_Lambda_Lambda_Lambda(
        key.op_arrow(),
        &mut Overload_Lambda_Lambda_Lambda::new(
            IsFastKey_Lambda_582 { no_gc, length: &raw mut length },
            IsFastKey_Lambda_586 { length: &raw mut length, no_gc },
            IsFastKey_Lambda_590 { _empty: 0 },
        ),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsFastKey_Lambda_582 {
    pub no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub length: *mut u32,
}

impl IsFastKey_Lambda_582 {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: internal_Tagged_c3d49<SeqOneByteString, Tagged_HeapObject>) -> bool {
        let chars = SeqOneByteString::GetChars(str_.op_arrow(), *(*this).no_gc) as *const u8;
        DoNotEscape_u8_u8_ptr(chars, *(*this).length as usize, *(*this).no_gc)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsFastKey_Lambda_586 {
    pub length: *mut u32,
    pub no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
}

impl IsFastKey_Lambda_586 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        str_: internal_Tagged_c3d49<ExternalOneByteString, Tagged_HeapObject>,
    ) -> bool {
        let chars = ExternalOneByteString::GetChars(str_.op_arrow());
        DoNotEscape_u8_u8_ptr(chars, *(*this).length as usize, *(*this).no_gc)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsFastKey_Lambda_590 {
    pub _empty: u8,
}

impl IsFastKey_Lambda_590 {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: internal_Tagged_c3d49<String_, Tagged_HeapObject>) -> bool { false }
}

pub unsafe fn CanFastSerializeJSArray(
    isolate: *mut Isolate,
    object: internal_Tagged_c3d49<JSArray, Tagged_HeapObject>,
) -> bool {
    // If the no elements protector is intact, Array.prototype and
    // Object.prototype are guaranteed to not have elements in any native context.
    if !Protectors::IsNoElementsIntact(isolate) {
        return false;
    }
    let map = HeapObject::map(object.op_arrow() as *const HeapObject);
    let native_context = Map::native_context(HeapObject::map(map.op_arrow() as *const HeapObject).op_arrow());
    let proto = Map::prototype(map.op_arrow()).base;
    Context::GetNoCell(native_context.op_arrow() as *mut Context, Context::INITIAL_ARRAY_PROTOTYPE_INDEX as i32)
        .base
        .op_eq::<1>(proto.base)
}

#[inline(always)]
pub unsafe fn CanFastSerializeJSObject(
    raw_object: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    isolate: *mut Isolate,
) -> bool {
    if IsCustomElementsReceiverMap(HeapObject::map(raw_object.op_arrow() as *const HeapObject)) {
        return false;
    }
    if !JSReceiver::HasFastProperties(raw_object.op_arrow() as *const JSReceiver) {
        return false;
    }
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let elements = JSObject::elements(raw_object.op_arrow());
    elements.base.base.op_eq::<1>(roots.empty_fixed_array().base.base.base)
        || elements.base.base.op_eq::<1>(roots.empty_slow_element_dictionary().base.base.base)
}

impl JsonStringifier {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).encoding_ = String_::ONE_BYTE_ENCODING;
        (*this).property_list_ = Handle::<FixedArray>::new();
        (*this).replacer_function_ = Handle::<JSReceiver>::new();
        (*this).gap_ = std::ptr::null_mut::<u16>();
        (*this).two_byte_ptr_ = std::ptr::null_mut::<u16>();
        (*this).indent_ = 0;
        (*this).part_length_ = Self::kInitialPartLength;
        (*this).current_index_ = 0;
        (*this).stack_nesting_level_ = 0;
        (*this).overflowed_ = false;
        (*this).need_stack_ = false;
        (*this).stack_ = vector_pair_Handle_Object_Handle_Object::new();
        JsonStringifier_SimplePropertyKeyCache::ctor(&raw mut (*this).key_cache_, isolate);
        (*this).one_byte_ptr_ = &raw mut (*this).one_byte_array_ as *mut u8;
        (*this).part_ptr_ = (*this).one_byte_ptr_ as *mut rt::c_void;
    }

    pub unsafe fn Stringify(
        this: *mut Self,
        object: Handle<JSAny>,
        replacer: Handle<JSAny>,
        gap: Handle<Object>,
    ) -> MaybeDirectHandle<Object> {
        if !Self::InitializeReplacer(this, replacer) {
            rt::check!(Isolate::has_exception((*this).isolate_), V8_Fatal, c"isolate_->has_exception()");
            return MaybeDirectHandle::<Object>::new();
        }
        if !IsUndefined(gap.internal_op_deref_const_2e33d()) && !Self::InitializeGap(this, gap) {
            rt::check!(Isolate::has_exception((*this).isolate_), V8_Fatal, c"isolate_->has_exception()");
            return MaybeDirectHandle::<Object>::new();
        }
        let mut result = Self::SerializeObject(this, object);
        if result == Self::NEED_STACK {
            (*this).indent_ = 0;
            (*this).current_index_ = 0;
            result = Self::SerializeObject(this, object);
        }
        if result == Self::UNCHANGED {
            return MaybeDirectHandle::<Object>::new_T_263::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(Self::factory(this) as *mut FactoryBase<Factory>),
            );
        }
        if result == Self::SUCCESS {
            if (*this).overflowed_ || (*this).current_index_ > String_::kMaxLength as usize {
                let isolate = (*this).isolate_;
                Isolate::Throw(
                    isolate,
                    Factory::NewInvalidStringLengthError(Isolate::factory(isolate)).internal_op_deref_const_1a7e3(),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            if (*this).encoding_ == String_::ONE_BYTE_ENCODING {
                return MaybeDirectHandle::<Object>::new_T_263::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromOneByte_Vector_const_u8_AllocationType_8cc15(
                        Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                        OneByteVector_usize((*this).one_byte_ptr_ as *const i8, (*this).current_index_),
                        allocation_type::kYoung,
                    )
                    .ToHandleChecked(),
                );
            } else {
                return MaybeDirectHandle::<Object>::internal_new_T_271_572d7::<String_>(
                    Factory::NewStringFromTwoByte(
                        Isolate::factory((*this).isolate_),
                        base_Vector_d161b::<u16>::new_T_usize((*this).two_byte_ptr_, (*this).current_index_),
                        allocation_type::kYoung,
                    ),
                );
            }
        }
        rt::check!(Isolate::has_exception((*this).isolate_), V8_Fatal, c"isolate_->has_exception()");
        MaybeDirectHandle::<Object>::new()
    }

    pub unsafe fn InitializeReplacer(this: *mut Self, replacer: Handle<JSAny>) -> bool {
        let is_array = Object::IsArray(DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(replacer));
        if is_array.v8_IsNothing_const_179c1() {
            return false;
        }
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const is_array) {
            let mut handle_scope = HandleScope::new((*this).isolate_);
            let _handle_scope = rt::guard(&raw mut handle_scope);
            let mut set = Factory::NewOrderedHashSet(Self::factory(this));
            let mut length_obj = DirectHandle::<Object>::new();
            if !Object::GetLengthFromArrayLike(
                (*this).isolate_,
                DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                    JSAny,
                    JSReceiver,
                >(
                    replacer, SourceLocation::CurrentIfDebug()
                )),
            )
            .internal_To_T_const_289_0bbc7(&raw mut length_obj)
            {
                return false;
            }
            let mut length: u32 = 0;
            if !Object::ToUint32(length_obj.internal_op_deref_const_1a7e3(), &raw mut length) {
                length = kMaxUInt32;
            }
            let mut i: u32 = 0;
            while i < length {
                'next: {
                    let mut element = Handle::<Object>::new();
                    let mut key = Handle::<String_>::new();
                    if !Object::GetElement(
                        (*this).isolate_,
                        DirectHandle::<JSAny>::internal_new_T_674_f08ef(replacer),
                        i,
                    )
                    .internal_To_T_const_80_722a3(&raw mut element)
                    {
                        return false;
                    }
                    if IsNumber(element.internal_op_deref_const_2e33d())
                        || IsString(element.internal_op_deref_const_2e33d())
                    {
                        if !Object::ToString_Object_Handle((*this).isolate_, element)
                            .internal_To_T_const_80_722a3(&raw mut key)
                        {
                            return false;
                        }
                    } else if IsJSPrimitiveWrapper(element.internal_op_deref_const_2e33d()) {
                        let value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                            JSPrimitiveWrapper::value(
                                internal_Cast_T_SourceLocation_520_d4b93::<Object, JSPrimitiveWrapper>(
                                    element,
                                    SourceLocation::CurrentIfDebug(),
                                )
                                .internal_op_arrow_const_e867b()
                                .op_arrow(),
                            )
                            .base,
                            (*this).isolate_,
                        );
                        if IsNumber(value.internal_op_deref_const_1a7e3())
                            || IsString(value.internal_op_deref_const_1a7e3())
                        {
                            if !Object::ToString_Object_Handle((*this).isolate_, element)
                                .internal_To_T_const_80_722a3(&raw mut key)
                            {
                                return false;
                            }
                        }
                    }
                    if key.base.is_null() {
                        break 'next;
                    }
                    // Object keys are internalized, so do it here.
                    key = Factory::InternalizeString_String_(Self::factory(this), key);
                    let set_candidate = OrderedHashSet::Add_Handle(
                        (*this).isolate_,
                        set,
                        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(key),
                    );
                    if !set_candidate.internal_ToHandle_T_const_64_1503d(&raw mut set) {
                        rt::check!(Isolate::has_exception((*this).isolate_), V8_Fatal, c"isolate_->has_exception()");
                        return false;
                    }
                }
                i = i.wrapping_add(1);
            }
            (*this).property_list_ =
                OrderedHashSet::ConvertToKeysArray((*this).isolate_, set, get_keys_conversion::kKeepNumbers);
            (*this).property_list_ = HandleScope::internal_CloseAndEscape_T_254_d0f9d::<FixedArray>(
                &raw mut handle_scope,
                (*this).property_list_,
            );
        } else if IsCallable(replacer.internal_op_deref_const_fd519().base) {
            (*this).replacer_function_ = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSReceiver>(
                replacer,
                SourceLocation::CurrentIfDebug(),
            );
        }
        true
    }

    pub unsafe fn InitializeGap(this: *mut Self, mut gap: Handle<Object>) -> bool {
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        if IsJSPrimitiveWrapper(gap.internal_op_deref_const_2e33d()) {
            let value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                JSPrimitiveWrapper::value(
                    internal_Cast_T_SourceLocation_520_d4b93::<Object, JSPrimitiveWrapper>(
                        gap,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                )
                .base,
                (*this).isolate_,
            );
            if IsString(value.internal_op_deref_const_1a7e3()) {
                if !Object::ToString_Object_Handle((*this).isolate_, gap)
                    .internal_To_T_const_80_6436d::<Object>(&raw mut gap)
                {
                    return false;
                }
            } else if IsNumber(value.internal_op_deref_const_1a7e3()) {
                if !Object::ToNumber_Object_Handle((*this).isolate_, gap)
                    .internal_To_T_const_80_6436d::<Object>(&raw mut gap)
                {
                    return false;
                }
            }
        }
        if IsString(gap.internal_op_deref_const_2e33d()) {
            let gap_string =
                internal_Cast_T_SourceLocation_520_d4b93::<Object, String_>(gap, SourceLocation::CurrentIfDebug());
            if String_::length(gap_string.internal_op_arrow_const_e867b().op_arrow()) > 0 {
                let gap_length = String_::length(gap_string.internal_op_arrow_const_e867b().op_arrow()).min(10);
                (*this).gap_ = NewArray::<u16>(gap_length.wrapping_add(1) as usize);
                String_::WriteToFlat_u16(gap_string.internal_op_deref_const_a21ff(), (*this).gap_, 0, gap_length);
                for i in 0..gap_length {
                    if *(*this).gap_.offset(i as isize) as i32 > String_::kMaxOneByteCharCode {
                        Self::ChangeEncoding(this);
                        break;
                    }
                }
                *(*this).gap_.offset(gap_length as isize) = 0;
            }
        } else if IsNumber(gap.internal_op_deref_const_2e33d()) {
            let value: f64 = rt::min(Object::NumberValue_Tagged_Object(gap.internal_op_deref_const_2e33d()), 10.0f64);
            if value > 0.0 {
                let gap_length = DoubleToUint32(value);
                (*this).gap_ = NewArray::<u16>(gap_length.wrapping_add(1) as usize);
                for i in 0..gap_length {
                    *(*this).gap_.offset(i as isize) = b' ' as u16;
                }
                *(*this).gap_.offset(gap_length as isize) = 0;
            }
        }
        true
    }

    pub unsafe fn ApplyToJsonFunction(
        this: *mut Self,
        mut object: Handle<JSAny>,
        mut key: DirectHandle<Object>,
    ) -> MaybeHandle<JSAny> {
        let mut scope = HandleScope::new((*this).isolate_);
        let _scope = rt::guard(&raw mut scope);
        // Retrieve toJSON function. The LookupIterator automatically handles
        // the ToObject() equivalent ("GetRoot") if {object} is a BigInt.
        let mut fun = DirectHandle::<Object>::new();
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
            it,
            (*this).isolate_,
            DirectHandle::<JSAny>::internal_new_T_674_f08ef(object),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_toJSON_string_e22c6(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            LookupIterator::PROTOTYPE_CHAIN_SKIP_INTERCEPTOR,
        );
        if !Object::GetProperty(it, false).internal_To_T_const_85_50569(&raw mut fun) {
            return MaybeHandle::<JSAny>::new_NullMaybeType(kNullMaybe);
        }
        if !IsCallable(fun.internal_op_deref_const_1a7e3()) {
            return MaybeHandle::<JSAny>::new_T_39::<JSAny>(object);
        }
        // Call toJSON function.
        if IsSmi_Tagged_Object(key.internal_op_deref_const_1a7e3()) {
            key = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                FactoryBase::<Factory>::internal_SmiToString_Tagged_Smi_NumberCacheMode_265c7(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                    Cast_Smi_Object_Tagged(key.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug()),
                    number_cache_mode::kBoth,
                ),
            );
        }
        let mut args: [DirectHandle<Object>; 1] = [key];
        if !internal_Cast_T_SourceLocation_520_bf315::<Object, JSAny>(
            Execution::Call(
                (*this).isolate_,
                fun,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(object),
                base_VectorOf_T_256_260ef::<DirectHandle<Object>, 1>(&raw mut args)
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
            ),
            SourceLocation::CurrentIfDebug(),
        )
        .internal_To_T_const_80_722a3(&raw mut object)
        {
            return MaybeHandle::<JSAny>::new_NullMaybeType(kNullMaybe);
        }
        MaybeHandle::<JSAny>::new_T_39::<JSAny>(HandleScope::CloseAndEscape_JSAny_Handle(&raw mut scope, object))
    }

    pub unsafe fn ApplyReplacerFunction(
        this: *mut Self,
        mut value: Handle<JSAny>,
        mut key: DirectHandle<Object>,
        initial_holder: DirectHandle<Object>,
    ) -> MaybeHandle<JSAny> {
        let mut scope = HandleScope::new((*this).isolate_);
        let _scope = rt::guard(&raw mut scope);
        if IsSmi_Tagged_Object(key.internal_op_deref_const_1a7e3()) {
            key = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                FactoryBase::<Factory>::internal_SmiToString_Tagged_Smi_NumberCacheMode_265c7(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                    Cast_Smi_Object_Tagged(key.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug()),
                    number_cache_mode::kBoth,
                ),
            );
        }
        let mut args: [DirectHandle<Object>; 2] =
            [key, DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(value)];
        let holder =
            Self::CurrentHolder(this, DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(value), initial_holder);
        if !internal_Cast_T_SourceLocation_520_bf315::<Object, JSAny>(
            Execution::Call(
                (*this).isolate_,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<JSReceiver>((*this).replacer_function_),
                DirectHandle::<Object>::new_T_669::<JSReceiver>(holder),
                base_VectorOf_T_256_260ef::<DirectHandle<Object>, 2>(&raw mut args)
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
            ),
            SourceLocation::CurrentIfDebug(),
        )
        .internal_To_T_const_80_722a3(&raw mut value)
        {
            return MaybeHandle::<JSAny>::new_NullMaybeType(kNullMaybe);
        }
        MaybeHandle::<JSAny>::new_T_39::<JSAny>(HandleScope::CloseAndEscape_JSAny_Handle(&raw mut scope, value))
    }

    pub unsafe fn CurrentHolder(
        this: *mut Self,
        value: DirectHandle<Object>,
        initial_holder: DirectHandle<Object>,
    ) -> DirectHandle<JSReceiver> {
        if vector_pair_Handle_Object_Handle_Object::empty(&raw const (*this).stack_) {
            let holder = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
                Self::factory(this),
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function((*this).isolate_)),
                allocation_type::kYoung,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ));
            JSObject::AddProperty_DirectHandle_Name(
                (*this).isolate_,
                holder,
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_empty_string_2ea47(
                        Self::factory(this) as *mut FactoryBase<Factory>
                    ),
                ),
                initial_holder,
                NONE,
            );
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(holder)
        } else {
            DirectHandle::<JSReceiver>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSReceiver>(
                    (*vector_pair_Handle_Object_Handle_Object::back(&raw mut (*this).stack_))
                        .second
                        .internal_op_deref_const_2e33d(),
                    SourceLocation::CurrentIfDebug(),
                ),
                (*this).isolate_,
            )
        }
    }

    pub unsafe fn StackPush(this: *mut Self, object: Handle<Object>, key: Handle<Object>) -> JsonStringifier_Result_ {
        if !(*this).need_stack_ {
            (*this).stack_nesting_level_ = (*this).stack_nesting_level_.wrapping_add(1);
            if (*this).stack_nesting_level_ > 10 {
                (*this).need_stack_ = true;
                return Self::NEED_STACK;
            }
            return Self::SUCCESS;
        }
        let check = StackLimitCheck::new((*this).isolate_);
        if check.HasOverflowed() {
            Isolate::StackOverflow((*this).isolate_);
            return Self::EXCEPTION;
        }
        let raw_obj = object.internal_op_deref_const_2e33d();
        let size = vector_pair_Handle_Object_Handle_Object::size(&raw const (*this).stack_);
        for i in 0..size {
            if (*vector_pair_Handle_Object_Handle_Object::op_index(&raw mut (*this).stack_, i))
                .second
                .internal_op_deref_const_2e33d()
                .base
                .op_eq::<1>(raw_obj.base)
            {
                let circle_description = Self::ConstructCircularStructureErrorMessage(
                    this,
                    DirectHandle::<Object>::internal_new_T_674_f08ef(key),
                    i,
                );
                let error = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Self::factory(this),
                        message_template::kCircularStructure,
                        circle_description,
                    ),
                );
                Isolate::Throw(
                    (*this).isolate_,
                    error.internal_op_deref_const_1a7e3(),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Self::EXCEPTION;
            }
        }
        vector_pair_Handle_Object_Handle_Object::__Cr_emplace_back_T_T_1091_e37cb(&raw mut (*this).stack_, key, object);
        Self::SUCCESS
    }

    pub unsafe fn StackPop(this: *mut Self) {
        if !(*this).need_stack_ {
            (*this).stack_nesting_level_ = (*this).stack_nesting_level_.wrapping_sub(1);
            return;
        }
        vector_pair_Handle_Object_Handle_Object::__Cr_pop_back_a6347(&raw mut (*this).stack_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CircularStructureMessageBuilder {
    pub builder_: IncrementalStringBuilder,
}

impl CircularStructureMessageBuilder {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        IncrementalStringBuilder::ctor(&raw mut (*this).builder_, isolate);
    }

    #[inline]
    pub unsafe fn AppendStartLine(this: *mut Self, start_object: DirectHandle<Object>) {
        IncrementalStringBuilder::AppendCString_i8(
            &raw mut (*this).builder_,
            *CircularStructureMessageBuilder_kStartPrefix.p(),
        );
        IncrementalStringBuilder::AppendCStringLiteral::<37, 37>(
            &raw mut (*this).builder_,
            c"starting at object with constructor ".as_ptr() as *const [i8; 37],
        );
        Self::AppendConstructorName(this, start_object);
    }

    #[inline]
    pub unsafe fn AppendNormalLine(this: *mut Self, key: DirectHandle<Object>, object: DirectHandle<Object>) {
        IncrementalStringBuilder::AppendCString_i8(
            &raw mut (*this).builder_,
            *CircularStructureMessageBuilder_kLinePrefix.p(),
        );
        Self::AppendKey(this, key);
        IncrementalStringBuilder::AppendCStringLiteral::<29, 29>(
            &raw mut (*this).builder_,
            c" -> object with constructor ".as_ptr() as *const [i8; 29],
        );
        Self::AppendConstructorName(this, object);
    }

    #[inline]
    pub unsafe fn AppendClosingLine(this: *mut Self, closing_key: DirectHandle<Object>) {
        IncrementalStringBuilder::AppendCString_i8(
            &raw mut (*this).builder_,
            *CircularStructureMessageBuilder_kEndPrefix.p(),
        );
        Self::AppendKey(this, closing_key);
        IncrementalStringBuilder::AppendCStringLiteral::<19, 19>(
            &raw mut (*this).builder_,
            c" closes the circle".as_ptr() as *const [i8; 19],
        );
    }

    #[inline]
    pub unsafe fn AppendEllipsis(this: *mut Self) {
        IncrementalStringBuilder::AppendCString_i8(
            &raw mut (*this).builder_,
            *CircularStructureMessageBuilder_kLinePrefix.p(),
        );
        IncrementalStringBuilder::AppendCStringLiteral::<4, 4>(
            &raw mut (*this).builder_,
            c"...".as_ptr() as *const [i8; 4],
        );
    }

    #[inline]
    pub unsafe fn Finish(this: *mut Self) -> MaybeDirectHandle<String_> {
        IncrementalStringBuilder::Finish(&raw mut (*this).builder_, kThrowOnError)
    }

    #[inline]
    pub unsafe fn AppendConstructorName(this: *mut Self, object: DirectHandle<Object>) {
        IncrementalStringBuilder::AppendCharacter(&raw mut (*this).builder_, 39);
        let constructor_name = JSReceiver::GetConstructorName(
            IncrementalStringBuilder::isolate(&raw mut (*this).builder_),
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(object, SourceLocation::CurrentIfDebug()),
        );
        IncrementalStringBuilder::AppendString_DirectHandle_String_(&raw mut (*this).builder_, constructor_name);
        IncrementalStringBuilder::AppendCharacter(&raw mut (*this).builder_, 39);
    }

    /// A key can either be a string, the empty string or a Smi.
    #[inline]
    pub unsafe fn AppendKey(this: *mut Self, key: DirectHandle<Object>) {
        if IsSmi_Tagged_Object(key.internal_op_deref_const_1a7e3()) {
            IncrementalStringBuilder::AppendCStringLiteral::<7, 7>(
                &raw mut (*this).builder_,
                c"index ".as_ptr() as *const [i8; 7],
            );
            Self::AppendSmi(
                this,
                Cast_Smi_Object_Tagged(key.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug()),
            );
            return;
        }
        rt::check!(IsString(key.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsString(*key)");
        let key_as_string =
            internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(key, SourceLocation::CurrentIfDebug());
        if String_::length(key_as_string.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == 0 {
            IncrementalStringBuilder::AppendCStringLiteral::<12, 12>(
                &raw mut (*this).builder_,
                c"<anonymous>".as_ptr() as *const [i8; 12],
            );
        } else {
            IncrementalStringBuilder::AppendCStringLiteral::<11, 11>(
                &raw mut (*this).builder_,
                c"property '".as_ptr() as *const [i8; 11],
            );
            IncrementalStringBuilder::AppendString_DirectHandle_String_(&raw mut (*this).builder_, key_as_string);
            IncrementalStringBuilder::AppendCharacter(&raw mut (*this).builder_, 39);
        }
    }

    #[inline]
    pub unsafe fn AppendSmi(this: *mut Self, smi: Tagged_Smi) {
        // sizeof(string) includes \0.
        rt::local!(chars, [i8; (size_of::<[i8; 12]>() - 1) as u32 as usize]);
        let buffer = base_Vector_02473::<i8>::new_T_usize(
            chars as *mut i8,
            CircularStructureMessageBuilder_AppendSmi_kBufferSize as usize,
        );
        IncrementalStringBuilder::AppendString(&raw mut (*this).builder_, IntToStringView(smi.value(), buffer));
    }
}

/// sizeof(string) includes \0.
pub const CircularStructureMessageBuilder_AppendSmi_kBufferSize: u32 = (size_of::<[i8; 12]>() - 1) as u32;

pub static CircularStructureMessageBuilder_kStartPrefix: rt::Const<*const i8> = rt::Const::new(c"\n    --> ".as_ptr());

pub static CircularStructureMessageBuilder_kEndPrefix: rt::Const<*const i8> = rt::Const::new(c"\n    --- ".as_ptr());

pub static CircularStructureMessageBuilder_kLinePrefix: rt::Const<*const i8> = rt::Const::new(c"\n    |     ".as_ptr());

impl JsonStringifier {
    /// Uses the current stack_ to provide a detailed error message of
    /// the objects involved in the circular structure.
    pub unsafe fn ConstructCircularStructureErrorMessage(
        this: *mut Self,
        last_key: DirectHandle<Object>,
        start_index: usize,
    ) -> Handle<String_> {
        rt::local!(builder, CircularStructureMessageBuilder);
        CircularStructureMessageBuilder::ctor(builder, (*this).isolate_);
        // We track the index to be printed next for better readability.
        let mut index = start_index;
        let stack_size = vector_pair_Handle_Object_Handle_Object::size(&raw const (*this).stack_);
        let v_1 = index;
        index = v_1.wrapping_add(1);
        CircularStructureMessageBuilder::AppendStartLine(
            builder,
            DirectHandle::<Object>::internal_new_T_674_f08ef(
                (*vector_pair_Handle_Object_Handle_Object::op_index(&raw mut (*this).stack_, v_1)).second,
            ),
        );
        // Append a maximum of kCircularErrorMessagePrefixCount normal lines.
        let prefix_end = stack_size.min(index.wrapping_add(Self::kCircularErrorMessagePrefixCount as usize));
        while index < prefix_end {
            CircularStructureMessageBuilder::AppendNormalLine(
                builder,
                DirectHandle::<Object>::internal_new_T_674_f08ef(
                    (*vector_pair_Handle_Object_Handle_Object::op_index(&raw mut (*this).stack_, index)).first,
                ),
                DirectHandle::<Object>::internal_new_T_674_f08ef(
                    (*vector_pair_Handle_Object_Handle_Object::op_index(&raw mut (*this).stack_, index)).second,
                ),
            );
            index = index.wrapping_add(1);
        }
        // If the circle consists of too many objects, we skip them and just
        // print an ellipsis.
        if stack_size > index.wrapping_add(Self::kCircularErrorMessagePostfixCount as usize) {
            CircularStructureMessageBuilder::AppendEllipsis(builder);
        }
        // Since we calculate the postfix lines from the back of the stack,
        // we have to ensure that lines are not printed twice.
        index = index.max(stack_size.wrapping_sub(Self::kCircularErrorMessagePostfixCount as usize));
        while index < stack_size {
            CircularStructureMessageBuilder::AppendNormalLine(
                builder,
                DirectHandle::<Object>::internal_new_T_674_f08ef(
                    (*vector_pair_Handle_Object_Handle_Object::op_index(&raw mut (*this).stack_, index)).first,
                ),
                DirectHandle::<Object>::internal_new_T_674_f08ef(
                    (*vector_pair_Handle_Object_Handle_Object::op_index(&raw mut (*this).stack_, index)).second,
                ),
            );
            index = index.wrapping_add(1);
        }
        CircularStructureMessageBuilder::AppendClosingLine(builder, last_key);
        let mut result = Handle::<String_>::new();
        if !indirect_handle_String_(CircularStructureMessageBuilder::Finish(builder), (*this).isolate_)
            .internal_To_T_const_80_722a3(&raw mut result)
        {
            return Handle::<String_>::new_T_172::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(Self::factory(this) as *mut FactoryBase<Factory>),
            );
        }
        result
    }
}

pub unsafe fn MayHaveInterestingProperties(
    isolate: *mut Isolate,
    object: internal_Tagged_c3d49<JSReceiver, Tagged_HeapObject>,
) -> bool {
    {
        rt::local!(iter, PrototypeIterator);
        PrototypeIterator::ctor(iter, isolate, object, kStartAtReceiver, PrototypeIterator::END_AT_NULL);
        while !PrototypeIterator::IsAtEnd(iter) {
            if Map::may_have_interesting_properties(
                HeapObject::map(PrototypeIterator::GetCurrent_JSPrototype(iter).base.op_arrow()).op_arrow(),
            ) {
                return true;
            }
            PrototypeIterator::Advance(iter);
        }
    }
    false
}

impl JsonStringifier {
    pub unsafe fn Serialize__0(
        this: *mut Self,
        mut object: Handle<JSAny>,
        comma: bool,
        key: Handle<Object>,
    ) -> JsonStringifier_Result_ {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate_);
        if StackLimitCheck::InterruptRequested(&raw mut interrupt_check, stack_guard_interrupt_level::kAnyEffect)
            && IsExceptionHole(StackGuard::HandleInterrupts(
                Isolate::stack_guard((*this).isolate_),
                stack_guard_interrupt_level::kAnyEffect,
            ))
        {
            return Self::EXCEPTION;
        }
        let initial_value = DirectHandle::<JSAny>::internal_new_T_674_f08ef(object);
        if !IsSmi_Tagged_Object(object.internal_op_deref_const_fd519().base) {
            let instance_type = Map::instance_type(
                HeapObject::map(
                    internal_Cast_T_SourceLocation_520_a53cd::<JSAny>(
                        object.internal_op_deref_const_fd519(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                )
                .op_arrow(),
            );
            if (IsJSReceiver_InstanceType(instance_type)
                && MayHaveInterestingProperties(
                    (*this).isolate_,
                    internal_Cast_T_SourceLocation_520_7b03b::<JSAny, JSReceiver>(
                        object.internal_op_deref_const_fd519(),
                        SourceLocation::CurrentIfDebug(),
                    ),
                ))
                || IsBigInt_InstanceType(instance_type)
            {
                if !(*this).need_stack_ && (*this).stack_nesting_level_ > 0 {
                    (*this).need_stack_ = true;
                    return Self::NEED_STACK;
                }
                (*this).need_stack_ = true;
                if !Self::ApplyToJsonFunction(this, object, DirectHandle::<Object>::internal_new_T_674_f08ef(key))
                    .internal_To_T_const_80_722a3(&raw mut object)
                {
                    return Self::EXCEPTION;
                }
            }
        }
        if !(*this).replacer_function_.base.is_null() {
            (*this).need_stack_ = true;
            if !Self::ApplyReplacerFunction(
                this,
                object,
                DirectHandle::<Object>::internal_new_T_674_f08ef(key),
                DirectHandle::<Object>::new_T_669::<JSAny>(initial_value),
            )
            .internal_To_T_const_80_722a3(&raw mut object)
            {
                return Self::EXCEPTION;
            }
        }
        if IsSmi_Tagged_Object(object.internal_op_deref_const_fd519().base) {
            return Self::SerializeSmi(
                this,
                internal_Cast_T_SourceLocation_520_16ead::<JSAny>(
                    object.internal_op_deref_const_fd519(),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
        let instance_type = Map::instance_type(
            HeapObject::map(
                internal_Cast_T_SourceLocation_520_a53cd::<JSAny>(
                    object.internal_op_deref_const_fd519(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
            .op_arrow(),
        );
        match instance_type {
            instance_types::HEAP_NUMBER_TYPE => Self::SerializeHeapNumber(
                this,
                DirectHandle::<HeapNumber>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                    JSAny,
                    HeapNumber,
                >(
                    object, SourceLocation::CurrentIfDebug()
                )),
            ),
            instance_types::BIGINT_TYPE => {
                Isolate::Throw(
                    (*this).isolate_,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Self::factory(this), message_template::kBigIntSerializeJSON)
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                Self::EXCEPTION
            }
            instance_types::ODDBALL_TYPE => match Oddball::kind(
                internal_Cast_T_SourceLocation_520_7b03b::<JSAny, Oddball>(
                    object.internal_op_deref_const_fd519(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ) {
                Oddball::kFalse => {
                    Self::AppendCStringLiteral::<6>(this, c"false".as_ptr() as *const [i8; 6]);
                    Self::SUCCESS
                }
                Oddball::kTrue => {
                    Self::AppendCStringLiteral::<5>(this, c"true".as_ptr() as *const [i8; 5]);
                    Self::SUCCESS
                }
                Oddball::kNull => {
                    Self::AppendCStringLiteral::<5>(this, c"null".as_ptr() as *const [i8; 5]);
                    Self::SUCCESS
                }
                _ => Self::UNCHANGED,
            },
            instance_types::JS_ARRAY_TYPE => Self::SerializeJSArray(
                this,
                internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSArray>(object, SourceLocation::CurrentIfDebug()),
                key,
            ),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE => {
                if !(*this).need_stack_ {
                    (*this).need_stack_ = true;
                    return Self::NEED_STACK;
                }
                Self::SerializeJSPrimitiveWrapper(
                    this,
                    internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSPrimitiveWrapper>(
                        object,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    key,
                )
            }
            instance_types::SYMBOL_TYPE => Self::UNCHANGED,
            instance_types::JS_RAW_JSON_TYPE => {
                let raw_json_obj =
                    DirectHandle::<JSRawJson>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                        JSAny,
                        JSRawJson,
                    >(
                        object, SourceLocation::CurrentIfDebug()
                    ));
                let raw_json: Handle<String_> = if JSRawJson::HasInitialLayout(
                    raw_json_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    (*this).isolate_,
                ) {
                    // Fast path: the object returned by JSON.rawJSON has its initial map
                    // intact.
                    internal_Cast_T_SourceLocation_520_d4b93::<Object, String_>(
                        handle_Object(
                            JSObject::InObjectPropertyAtOffset(
                                raw_json_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSObject,
                                size_of::<JSRawJson>() as i32,
                            ),
                            (*this).isolate_,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    )
                } else {
                    // Slow path: perform a property get for "rawJSON". Because raw JSON
                    // objects are created frozen, it is still guaranteed that there will
                    // be a property named "rawJSON" that is a String. Their initial maps
                    // only change due to VM-internal operations like being optimized for
                    // being used as a prototype.
                    internal_Cast_T_SourceLocation_520_d4b93::<Object, String_>(
                        JSReceiver::GetProperty_DirectHandle_Name(
                            (*this).isolate_,
                            DirectHandle::<JSReceiver>::new_T_669::<JSRawJson>(raw_json_obj),
                            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                                FactoryBase::<Factory>::internal_raw_json_string_6f3d8(Isolate::factory(
                                    (*this).isolate_,
                                )
                                    as *mut FactoryBase<Factory>),
                            ),
                        )
                        .ToHandleChecked(),
                        SourceLocation::CurrentIfDebug(),
                    )
                };
                Self::AppendString(this, raw_json);
                Self::SUCCESS
            }
            instance_types::HOLE_TYPE => rt::fatal!(V8_Fatal, c"unreachable code"),
            instance_types::WASM_STRUCT_TYPE
            | instance_types::WASM_CUSTOM_MAP_TYPE
            | instance_types::WASM_ARRAY_TYPE => Self::UNCHANGED,
            _ => {
                if IsString_InstanceType(instance_type) {
                    Self::SerializeString_0(
                        this,
                        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, String_>(
                            object,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                    Self::SUCCESS
                } else {
                    // Make sure that we have a JSReceiver before we cast it to one.
                    // If we ever leak an internal object that is not a JSReceiver it could
                    // end up here and lead to a type confusion.
                    rt::check!(
                        IsJSReceiver(object.internal_op_deref_const_fd519().base),
                        V8_Fatal,
                        c"IsJSReceiver(*object)"
                    );
                    if IsCallable_Tagged_HeapObject(internal_Cast_T_SourceLocation_520_a53cd::<JSAny>(
                        object.internal_op_deref_const_fd519(),
                        SourceLocation::CurrentIfDebug(),
                    )) {
                        return Self::UNCHANGED;
                    }
                    // Go to slow path for global proxy and objects requiring access checks.
                    if IsJSProxy_InstanceType(instance_type) {
                        return Self::SerializeJSProxy(
                            this,
                            internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSProxy>(
                                object,
                                SourceLocation::CurrentIfDebug(),
                            ),
                            key,
                        );
                    }
                    // WASM_{STRUCT,ARRAY}_TYPE are handled in `case:` blocks above.
                    Self::SerializeJSObject(
                        this,
                        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSObject>(
                            object,
                            SourceLocation::CurrentIfDebug(),
                        ),
                        key,
                    )
                }
            }
        }
    }

    pub unsafe fn Serialize__1(
        this: *mut Self,
        mut object: Handle<JSAny>,
        comma: bool,
        key: Handle<Object>,
    ) -> JsonStringifier_Result_ {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate_);
        if StackLimitCheck::InterruptRequested(&raw mut interrupt_check, stack_guard_interrupt_level::kAnyEffect)
            && IsExceptionHole(StackGuard::HandleInterrupts(
                Isolate::stack_guard((*this).isolate_),
                stack_guard_interrupt_level::kAnyEffect,
            ))
        {
            return Self::EXCEPTION;
        }
        let initial_value = DirectHandle::<JSAny>::internal_new_T_674_f08ef(object);
        if !IsSmi_Tagged_Object(object.internal_op_deref_const_fd519().base) {
            let instance_type = Map::instance_type(
                HeapObject::map(
                    internal_Cast_T_SourceLocation_520_a53cd::<JSAny>(
                        object.internal_op_deref_const_fd519(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                )
                .op_arrow(),
            );
            if (IsJSReceiver_InstanceType(instance_type)
                && MayHaveInterestingProperties(
                    (*this).isolate_,
                    internal_Cast_T_SourceLocation_520_7b03b::<JSAny, JSReceiver>(
                        object.internal_op_deref_const_fd519(),
                        SourceLocation::CurrentIfDebug(),
                    ),
                ))
                || IsBigInt_InstanceType(instance_type)
            {
                if !(*this).need_stack_ && (*this).stack_nesting_level_ > 0 {
                    (*this).need_stack_ = true;
                    return Self::NEED_STACK;
                }
                (*this).need_stack_ = true;
                if !Self::ApplyToJsonFunction(this, object, DirectHandle::<Object>::internal_new_T_674_f08ef(key))
                    .internal_To_T_const_80_722a3(&raw mut object)
                {
                    return Self::EXCEPTION;
                }
            }
        }
        if !(*this).replacer_function_.base.is_null() {
            (*this).need_stack_ = true;
            if !Self::ApplyReplacerFunction(
                this,
                object,
                DirectHandle::<Object>::internal_new_T_674_f08ef(key),
                DirectHandle::<Object>::new_T_669::<JSAny>(initial_value),
            )
            .internal_To_T_const_80_722a3(&raw mut object)
            {
                return Self::EXCEPTION;
            }
        }
        if IsSmi_Tagged_Object(object.internal_op_deref_const_fd519().base) {
            Self::SerializeDeferredKey(this, comma, key);
            return Self::SerializeSmi(
                this,
                internal_Cast_T_SourceLocation_520_16ead::<JSAny>(
                    object.internal_op_deref_const_fd519(),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
        let instance_type = Map::instance_type(
            HeapObject::map(
                internal_Cast_T_SourceLocation_520_a53cd::<JSAny>(
                    object.internal_op_deref_const_fd519(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
            .op_arrow(),
        );
        match instance_type {
            instance_types::HEAP_NUMBER_TYPE => {
                Self::SerializeDeferredKey(this, comma, key);
                Self::SerializeHeapNumber(
                    this,
                    DirectHandle::<HeapNumber>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                        JSAny,
                        HeapNumber,
                    >(
                        object, SourceLocation::CurrentIfDebug()
                    )),
                )
            }
            instance_types::BIGINT_TYPE => {
                Isolate::Throw(
                    (*this).isolate_,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Self::factory(this), message_template::kBigIntSerializeJSON)
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                Self::EXCEPTION
            }
            instance_types::ODDBALL_TYPE => match Oddball::kind(
                internal_Cast_T_SourceLocation_520_7b03b::<JSAny, Oddball>(
                    object.internal_op_deref_const_fd519(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ) {
                Oddball::kFalse => {
                    Self::SerializeDeferredKey(this, comma, key);
                    Self::AppendCStringLiteral::<6>(this, c"false".as_ptr() as *const [i8; 6]);
                    Self::SUCCESS
                }
                Oddball::kTrue => {
                    Self::SerializeDeferredKey(this, comma, key);
                    Self::AppendCStringLiteral::<5>(this, c"true".as_ptr() as *const [i8; 5]);
                    Self::SUCCESS
                }
                Oddball::kNull => {
                    Self::SerializeDeferredKey(this, comma, key);
                    Self::AppendCStringLiteral::<5>(this, c"null".as_ptr() as *const [i8; 5]);
                    Self::SUCCESS
                }
                _ => Self::UNCHANGED,
            },
            instance_types::JS_ARRAY_TYPE => {
                Self::SerializeDeferredKey(this, comma, key);
                Self::SerializeJSArray(
                    this,
                    internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSArray>(
                        object,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    key,
                )
            }
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE => {
                if !(*this).need_stack_ {
                    (*this).need_stack_ = true;
                    return Self::NEED_STACK;
                }
                Self::SerializeDeferredKey(this, comma, key);
                Self::SerializeJSPrimitiveWrapper(
                    this,
                    internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSPrimitiveWrapper>(
                        object,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    key,
                )
            }
            instance_types::SYMBOL_TYPE => Self::UNCHANGED,
            instance_types::JS_RAW_JSON_TYPE => {
                Self::SerializeDeferredKey(this, comma, key);
                let raw_json_obj =
                    DirectHandle::<JSRawJson>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                        JSAny,
                        JSRawJson,
                    >(
                        object, SourceLocation::CurrentIfDebug()
                    ));
                let raw_json: Handle<String_> = if JSRawJson::HasInitialLayout(
                    raw_json_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    (*this).isolate_,
                ) {
                    // Fast path: the object returned by JSON.rawJSON has its initial map
                    // intact.
                    internal_Cast_T_SourceLocation_520_d4b93::<Object, String_>(
                        handle_Object(
                            JSObject::InObjectPropertyAtOffset(
                                raw_json_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSObject,
                                size_of::<JSRawJson>() as i32,
                            ),
                            (*this).isolate_,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    )
                } else {
                    // Slow path: perform a property get for "rawJSON". Because raw JSON
                    // objects are created frozen, it is still guaranteed that there will
                    // be a property named "rawJSON" that is a String. Their initial maps
                    // only change due to VM-internal operations like being optimized for
                    // being used as a prototype.
                    internal_Cast_T_SourceLocation_520_d4b93::<Object, String_>(
                        JSReceiver::GetProperty_DirectHandle_Name(
                            (*this).isolate_,
                            DirectHandle::<JSReceiver>::new_T_669::<JSRawJson>(raw_json_obj),
                            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                                FactoryBase::<Factory>::internal_raw_json_string_6f3d8(Isolate::factory(
                                    (*this).isolate_,
                                )
                                    as *mut FactoryBase<Factory>),
                            ),
                        )
                        .ToHandleChecked(),
                        SourceLocation::CurrentIfDebug(),
                    )
                };
                Self::AppendString(this, raw_json);
                Self::SUCCESS
            }
            instance_types::HOLE_TYPE => rt::fatal!(V8_Fatal, c"unreachable code"),
            instance_types::WASM_STRUCT_TYPE
            | instance_types::WASM_CUSTOM_MAP_TYPE
            | instance_types::WASM_ARRAY_TYPE => Self::UNCHANGED,
            _ => {
                if IsString_InstanceType(instance_type) {
                    Self::SerializeDeferredKey(this, comma, key);
                    Self::SerializeString_0(
                        this,
                        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, String_>(
                            object,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                    Self::SUCCESS
                } else {
                    // Make sure that we have a JSReceiver before we cast it to one.
                    // If we ever leak an internal object that is not a JSReceiver it could
                    // end up here and lead to a type confusion.
                    rt::check!(
                        IsJSReceiver(object.internal_op_deref_const_fd519().base),
                        V8_Fatal,
                        c"IsJSReceiver(*object)"
                    );
                    if IsCallable_Tagged_HeapObject(internal_Cast_T_SourceLocation_520_a53cd::<JSAny>(
                        object.internal_op_deref_const_fd519(),
                        SourceLocation::CurrentIfDebug(),
                    )) {
                        return Self::UNCHANGED;
                    }
                    // Go to slow path for global proxy and objects requiring access checks.
                    Self::SerializeDeferredKey(this, comma, key);
                    if IsJSProxy_InstanceType(instance_type) {
                        return Self::SerializeJSProxy(
                            this,
                            internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSProxy>(
                                object,
                                SourceLocation::CurrentIfDebug(),
                            ),
                            key,
                        );
                    }
                    // WASM_{STRUCT,ARRAY}_TYPE are handled in `case:` blocks above.
                    Self::SerializeJSObject(
                        this,
                        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSObject>(
                            object,
                            SourceLocation::CurrentIfDebug(),
                        ),
                        key,
                    )
                }
            }
        }
    }

    pub unsafe fn SerializeJSPrimitiveWrapper(
        this: *mut Self,
        object: Handle<JSPrimitiveWrapper>,
        key: Handle<Object>,
    ) -> JsonStringifier_Result_ {
        let raw = JSPrimitiveWrapper::value(object.internal_op_arrow_const_e867b().op_arrow()).base;
        if IsString(raw) {
            let mut value = Handle::<Object>::new();
            if !Object::ToString::<JSPrimitiveWrapper>((*this).isolate_, object)
                .internal_To_T_const_80_6436d::<Object>(&raw mut value)
            {
                return Self::EXCEPTION;
            }
            Self::SerializeString_0(
                this,
                internal_Cast_T_SourceLocation_520_d4b93::<Object, String_>(value, SourceLocation::CurrentIfDebug()),
            );
        } else if IsNumber(raw) {
            let mut value = DirectHandle::<Object>::new();
            if !Object::ToNumber_JSPrimitiveWrapper_Handle((*this).isolate_, object)
                .internal_To_T_const_85_94851::<Object>(&raw mut value)
            {
                return Self::EXCEPTION;
            }
            if IsSmi_Tagged_Object(value.internal_op_deref_const_1a7e3()) {
                return Self::SerializeSmi(
                    this,
                    Cast_Smi_Object_Tagged(value.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug()),
                );
            }
            Self::SerializeHeapNumber(
                this,
                internal_Cast_T_SourceLocation_520_cef79::<Object, HeapNumber>(value, SourceLocation::CurrentIfDebug()),
            );
        } else if IsBigInt(raw) {
            Isolate::Throw(
                (*this).isolate_,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Self::factory(this), message_template::kBigIntSerializeJSON)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Self::EXCEPTION;
        } else if IsBoolean(raw) {
            if IsTrue(raw) {
                Self::AppendCStringLiteral::<5>(this, c"true".as_ptr() as *const [i8; 5]);
            } else {
                Self::AppendCStringLiteral::<6>(this, c"false".as_ptr() as *const [i8; 6]);
            }
        } else {
            // ES6 24.3.2.1 step 10.c, serialize as an ordinary JSObject.
            return Self::SerializeJSObject(this, Handle::<JSObject>::new_T_172::<JSPrimitiveWrapper>(object), key);
        }
        Self::SUCCESS
    }

    pub unsafe fn SerializeSmi(this: *mut Self, object: Tagged_Smi) -> JsonStringifier_Result_ {
        // sizeof(string) includes \0.
        rt::local!(chars, [i8; (size_of::<[i8; 12]>() - 1) as u32 as usize]);
        let buffer =
            base_Vector_02473::<i8>::new_T_usize(chars as *mut i8, JsonStringifier_SerializeSmi_kBufferSize as usize);
        Self::AppendString_i8(this, IntToStringView(object.value(), buffer));
        Self::SUCCESS
    }
}

/// sizeof(string) includes \0.
pub const JsonStringifier_SerializeSmi_kBufferSize: u32 = (size_of::<[i8; 12]>() - 1) as u32;

impl JsonStringifier {
    pub unsafe fn SerializeDouble(this: *mut Self, number: f64) -> JsonStringifier_Result_ {
        if isinf_f64(number) || isnan_f64(number) {
            Self::AppendCStringLiteral::<5>(this, c"null".as_ptr() as *const [i8; 5]);
            return Self::SUCCESS;
        }
        rt::local!(chars, [i8; 100]);
        let buffer = base_Vector_02473::<i8>::new_T_usize(
            chars as *mut i8,
            JsonStringifier_SerializeDouble_kBufferSize as usize,
        );
        let str_ = DoubleToStringView(number, buffer);
        Self::AppendString_i8(this, str_);
        Self::SUCCESS
    }
}

pub const JsonStringifier_SerializeDouble_kBufferSize: u32 = 100;

impl JsonStringifier {
    #[inline(always)]
    pub unsafe fn SerializeJSArray(
        this: *mut Self,
        object: Handle<JSArray>,
        key: Handle<Object>,
    ) -> JsonStringifier_Result_ {
        let mut length: u32 = 0;
        rt::check!(
            Object::ToArrayLength(
                JSArray::length(object.internal_op_arrow_const_e867b().op_arrow()).base,
                &raw mut length
            ),
            V8_Fatal,
            c"Object::ToArrayLength(object->length(), &length)"
        );
        if length == 0 {
            Self::AppendCStringLiteral::<3>(this, c"[]".as_ptr() as *const [i8; 3]);
            return Self::SUCCESS;
        }
        let stack_push = Self::StackPush(this, Handle::<Object>::new_T_172::<JSArray>(object), key);
        if stack_push != Self::SUCCESS {
            return stack_push;
        }
        Self::AppendCharacter(this, b'[');
        Self::Indent(this);
        let mut slow_path_index: u32 = 0;
        let mut result = Self::UNCHANGED;
        if (*this).replacer_function_.base.is_null() {
            match JSObject::GetElementsKind(object.internal_op_arrow_const_e867b().op_arrow() as *const JSObject) {
                PACKED_SMI_ELEMENTS => {
                    result = Self::SerializeFixedArrayWithInterruptCheck_0(
                        this,
                        DirectHandle::<JSArray>::internal_new_T_674_f08ef(object),
                        length,
                        &raw mut slow_path_index,
                    );
                }
                HOLEY_SMI_ELEMENTS => {
                    result = Self::SerializeFixedArrayWithInterruptCheck_1(
                        this,
                        DirectHandle::<JSArray>::internal_new_T_674_f08ef(object),
                        length,
                        &raw mut slow_path_index,
                    );
                }
                PACKED_ELEMENTS => {
                    result = Self::SerializeFixedArrayWithPossibleTransitions_2(
                        this,
                        DirectHandle::<JSArray>::internal_new_T_674_f08ef(object),
                        length,
                        &raw mut slow_path_index,
                    );
                }
                HOLEY_ELEMENTS => {
                    result = Self::SerializeFixedArrayWithPossibleTransitions_3(
                        this,
                        DirectHandle::<JSArray>::internal_new_T_674_f08ef(object),
                        length,
                        &raw mut slow_path_index,
                    );
                }
                PACKED_DOUBLE_ELEMENTS => {
                    result = Self::SerializeFixedArrayWithInterruptCheck_4(
                        this,
                        DirectHandle::<JSArray>::internal_new_T_674_f08ef(object),
                        length,
                        &raw mut slow_path_index,
                    );
                }
                HOLEY_DOUBLE_ELEMENTS => {
                    result = Self::SerializeFixedArrayWithInterruptCheck_5(
                        this,
                        DirectHandle::<JSArray>::internal_new_T_674_f08ef(object),
                        length,
                        &raw mut slow_path_index,
                    );
                }
                _ => {}
            }
        }
        if result == Self::UNCHANGED {
            // Slow path for non-fast elements and fall-back in edge cases.
            result = Self::SerializeArrayLikeSlow(
                this,
                DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(object),
                slow_path_index,
                length,
            );
        }
        if result != Self::SUCCESS {
            return result;
        }
        Self::Unindent(this);
        Self::NewLine(this);
        Self::AppendCharacter(this, b']');
        Self::StackPop(this);
        Self::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn SerializeFixedArrayWithInterruptCheck_5(
        this: *mut Self,
        array: DirectHandle<JSArray>,
        length: u32,
        slow_path_index: *mut u32,
    ) -> JsonStringifier_Result_ {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate_);
        let kInterruptLength: u32 = 4000;
        let mut limit = length.min(kInterruptLength);
        let is_holey = true;
        let bailout_on_hole: bool = if is_holey {
            !CanFastSerializeJSArray((*this).isolate_, array.internal_op_deref_const_6bcd5())
        } else {
            true
        };
        let mut i: u32 = 0;
        loop {
            while i < limit {
                let result = Self::SerializeFixedArrayElement_5_FixedDoubleArray(
                    this,
                    internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedDoubleArray>(
                        JSObject::elements(
                            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    i,
                    array.internal_op_deref_const_6bcd5(),
                    bailout_on_hole,
                );
                if result != Self::SUCCESS {
                    *slow_path_index = i;
                    return result;
                }
                i = i.wrapping_add(1);
            }
            if i >= length {
                return Self::SUCCESS;
            }
            limit = length.min(limit.wrapping_add(kInterruptLength));
            if StackLimitCheck::InterruptRequested(&raw mut interrupt_check, stack_guard_interrupt_level::kAnyEffect)
                && IsExceptionHole(StackGuard::HandleInterrupts(
                    Isolate::stack_guard((*this).isolate_),
                    stack_guard_interrupt_level::kAnyEffect,
                ))
            {
                return Self::EXCEPTION;
            }
        }
    }

    #[inline(always)]
    pub unsafe fn SerializeFixedArrayWithInterruptCheck_1(
        this: *mut Self,
        array: DirectHandle<JSArray>,
        length: u32,
        slow_path_index: *mut u32,
    ) -> JsonStringifier_Result_ {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate_);
        let kInterruptLength: u32 = 4000;
        let mut limit = length.min(kInterruptLength);
        let is_holey = true;
        let bailout_on_hole: bool = if is_holey {
            !CanFastSerializeJSArray((*this).isolate_, array.internal_op_deref_const_6bcd5())
        } else {
            true
        };
        let mut i: u32 = 0;
        loop {
            while i < limit {
                let result = Self::SerializeFixedArrayElement_1_FixedArray(
                    this,
                    internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                        JSObject::elements(
                            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    i,
                    array.internal_op_deref_const_6bcd5(),
                    bailout_on_hole,
                );
                if result != Self::SUCCESS {
                    *slow_path_index = i;
                    return result;
                }
                i = i.wrapping_add(1);
            }
            if i >= length {
                return Self::SUCCESS;
            }
            limit = length.min(limit.wrapping_add(kInterruptLength));
            if StackLimitCheck::InterruptRequested(&raw mut interrupt_check, stack_guard_interrupt_level::kAnyEffect)
                && IsExceptionHole(StackGuard::HandleInterrupts(
                    Isolate::stack_guard((*this).isolate_),
                    stack_guard_interrupt_level::kAnyEffect,
                ))
            {
                return Self::EXCEPTION;
            }
        }
    }

    #[inline(always)]
    pub unsafe fn SerializeFixedArrayWithInterruptCheck_4(
        this: *mut Self,
        array: DirectHandle<JSArray>,
        length: u32,
        slow_path_index: *mut u32,
    ) -> JsonStringifier_Result_ {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate_);
        let kInterruptLength: u32 = 4000;
        let mut limit = length.min(kInterruptLength);
        let is_holey = false;
        let bailout_on_hole: bool = if is_holey {
            !CanFastSerializeJSArray((*this).isolate_, array.internal_op_deref_const_6bcd5())
        } else {
            true
        };
        let mut i: u32 = 0;
        loop {
            while i < limit {
                Self::SerializeFixedArrayElement_4_FixedDoubleArray(
                    this,
                    internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedDoubleArray>(
                        JSObject::elements(
                            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    i,
                    array.internal_op_deref_const_6bcd5(),
                    bailout_on_hole,
                );
                i = i.wrapping_add(1);
            }
            if i >= length {
                return Self::SUCCESS;
            }
            limit = length.min(limit.wrapping_add(kInterruptLength));
            if StackLimitCheck::InterruptRequested(&raw mut interrupt_check, stack_guard_interrupt_level::kAnyEffect)
                && IsExceptionHole(StackGuard::HandleInterrupts(
                    Isolate::stack_guard((*this).isolate_),
                    stack_guard_interrupt_level::kAnyEffect,
                ))
            {
                return Self::EXCEPTION;
            }
        }
    }

    #[inline(always)]
    pub unsafe fn SerializeFixedArrayWithInterruptCheck_0(
        this: *mut Self,
        array: DirectHandle<JSArray>,
        length: u32,
        slow_path_index: *mut u32,
    ) -> JsonStringifier_Result_ {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate_);
        let kInterruptLength: u32 = 4000;
        let mut limit = length.min(kInterruptLength);
        let is_holey = false;
        let bailout_on_hole: bool = if is_holey {
            !CanFastSerializeJSArray((*this).isolate_, array.internal_op_deref_const_6bcd5())
        } else {
            true
        };
        let mut i: u32 = 0;
        loop {
            while i < limit {
                Self::SerializeFixedArrayElement_0_FixedArray(
                    this,
                    internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                        JSObject::elements(
                            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    i,
                    array.internal_op_deref_const_6bcd5(),
                    bailout_on_hole,
                );
                i = i.wrapping_add(1);
            }
            if i >= length {
                return Self::SUCCESS;
            }
            limit = length.min(limit.wrapping_add(kInterruptLength));
            if StackLimitCheck::InterruptRequested(&raw mut interrupt_check, stack_guard_interrupt_level::kAnyEffect)
                && IsExceptionHole(StackGuard::HandleInterrupts(
                    Isolate::stack_guard((*this).isolate_),
                    stack_guard_interrupt_level::kAnyEffect,
                ))
            {
                return Self::EXCEPTION;
            }
        }
    }

    #[inline(always)]
    pub unsafe fn SerializeFixedArrayWithPossibleTransitions_3(
        this: *mut Self,
        array: DirectHandle<JSArray>,
        length: u32,
        slow_path_index: *mut u32,
    ) -> JsonStringifier_Result_ {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        let old_length = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
            (*this).isolate_,
        );
        let is_holey = true;
        let mut should_check_treat_hole_as_undefined = true;
        for i in 0..length {
            if JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .base
                .base
                .op_ne::<1>(old_length.internal_op_deref_const_1a7e3().base)
                || 3 != JSObject::GetElementsKind(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
                )
            {
                // Array was modified during SerializeElement.
                *slow_path_index = i;
                return Self::UNCHANGED;
            }
            let current_element = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                    JSObject::elements(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            );
            if is_holey && IsTheHole(current_element) {
                if should_check_treat_hole_as_undefined {
                    if !CanFastSerializeJSArray((*this).isolate_, array.internal_op_deref_const_6bcd5()) {
                        *slow_path_index = i;
                        return Self::UNCHANGED;
                    }
                    should_check_treat_hole_as_undefined = false;
                }
                Self::Separator(this, i == 0);
                Self::AppendCStringLiteral::<5>(this, c"null".as_ptr() as *const [i8; 5]);
            } else {
                Self::Separator(this, i == 0);
                let result = Self::SerializeElement(
                    this,
                    (*this).isolate_,
                    internal_handle_T_Isolate_ptr_72_a2e4f::<JSAny>(
                        internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<JSAny>(
                            current_element,
                            SourceLocation::CurrentIfDebug(),
                        ),
                        (*this).isolate_,
                    ),
                    i as i32,
                );
                if result == Self::UNCHANGED {
                    Self::AppendCStringLiteral::<5>(this, c"null".as_ptr() as *const [i8; 5]);
                } else if result != Self::SUCCESS {
                    return result;
                }
                should_check_treat_hole_as_undefined = true;
            }
        }
        Self::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn SerializeFixedArrayWithPossibleTransitions_2(
        this: *mut Self,
        array: DirectHandle<JSArray>,
        length: u32,
        slow_path_index: *mut u32,
    ) -> JsonStringifier_Result_ {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        let old_length = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
            (*this).isolate_,
        );
        let is_holey = false;
        let mut should_check_treat_hole_as_undefined = true;
        for i in 0..length {
            if JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .base
                .base
                .op_ne::<1>(old_length.internal_op_deref_const_1a7e3().base)
                || 2 != JSObject::GetElementsKind(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
                )
            {
                // Array was modified during SerializeElement.
                *slow_path_index = i;
                return Self::UNCHANGED;
            }
            let current_element = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                    JSObject::elements(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            );
            if is_holey && IsTheHole(current_element) {
                if should_check_treat_hole_as_undefined {
                    if !CanFastSerializeJSArray((*this).isolate_, array.internal_op_deref_const_6bcd5()) {
                        *slow_path_index = i;
                        return Self::UNCHANGED;
                    }
                    should_check_treat_hole_as_undefined = false;
                }
                Self::Separator(this, i == 0);
                Self::AppendCStringLiteral::<5>(this, c"null".as_ptr() as *const [i8; 5]);
            } else {
                Self::Separator(this, i == 0);
                let result = Self::SerializeElement(
                    this,
                    (*this).isolate_,
                    internal_handle_T_Isolate_ptr_72_a2e4f::<JSAny>(
                        internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<JSAny>(
                            current_element,
                            SourceLocation::CurrentIfDebug(),
                        ),
                        (*this).isolate_,
                    ),
                    i as i32,
                );
                if result == Self::UNCHANGED {
                    Self::AppendCStringLiteral::<5>(this, c"null".as_ptr() as *const [i8; 5]);
                } else if result != Self::SUCCESS {
                    return result;
                }
            }
        }
        Self::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn SerializeFixedArrayElement_5_FixedDoubleArray(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedDoubleArray, Tagged_HeapObject>,
        i: u32,
        array: internal_Tagged_c3d49<JSArray, Tagged_HeapObject>,
        bailout_on_hole: bool,
    ) -> JsonStringifier_Result_ {
        if FixedDoubleArray::is_the_hole_Isolate_ptr(elements.op_arrow(), (*this).isolate_, i) {
            if bailout_on_hole {
                return Self::UNCHANGED;
            }
            Self::Separator(this, i == 0);
            Self::AppendCStringLiteral::<5>(this, c"null".as_ptr() as *const [i8; 5]);
            return Self::SUCCESS;
        }
        Self::Separator(this, i == 0);
        Self::SerializeDouble(this, FixedDoubleArray::get_scalar(elements.op_arrow(), i));
        Self::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn SerializeFixedArrayElement_1_FixedArray(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        i: u32,
        array: internal_Tagged_c3d49<JSArray, Tagged_HeapObject>,
        bailout_on_hole: bool,
    ) -> JsonStringifier_Result_ {
        if FixedArray::is_the_hole(elements.op_arrow(), (*this).isolate_, i) {
            if bailout_on_hole {
                return Self::UNCHANGED;
            }
            Self::Separator(this, i == 0);
            Self::AppendCStringLiteral::<5>(this, c"null".as_ptr() as *const [i8; 5]);
            return Self::SUCCESS;
        }
        Self::Separator(this, i == 0);
        Self::SerializeSmi(
            this,
            Cast_Smi_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    elements.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        Self::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn SerializeFixedArrayElement_4_FixedDoubleArray(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedDoubleArray, Tagged_HeapObject>,
        i: u32,
        array: internal_Tagged_c3d49<JSArray, Tagged_HeapObject>,
        bailout_on_hole: bool,
    ) -> JsonStringifier_Result_ {
        Self::Separator(this, i == 0);
        Self::SerializeDouble(this, FixedDoubleArray::get_scalar(elements.op_arrow(), i));
        Self::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn SerializeFixedArrayElement_0_FixedArray(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        i: u32,
        array: internal_Tagged_c3d49<JSArray, Tagged_HeapObject>,
        bailout_on_hole: bool,
    ) -> JsonStringifier_Result_ {
        Self::Separator(this, i == 0);
        Self::SerializeSmi(
            this,
            Cast_Smi_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    elements.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        Self::SUCCESS
    }

    pub unsafe fn SerializeArrayLikeSlow(
        this: *mut Self,
        object: DirectHandle<JSReceiver>,
        start: u32,
        length: u32,
    ) -> JsonStringifier_Result_ {
        if !(*this).need_stack_ {
            (*this).need_stack_ = true;
            return Self::NEED_STACK;
        }
        // We need to write out at least two characters per array element.
        if length > JsonStringifier_SerializeArrayLikeSlow_kMaxSerializableArrayLength {
            Isolate::Throw(
                (*this).isolate_,
                Factory::NewInvalidStringLengthError(Isolate::factory((*this).isolate_))
                    .internal_op_deref_const_1a7e3(),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Self::EXCEPTION;
        }
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        for i in start..length {
            Self::Separator(this, i == 0);
            let mut element = Handle::<Object>::new();
            if !JSReceiver::GetElement((*this).isolate_, object, i).internal_To_T_const_80_722a3(&raw mut element) {
                return Self::EXCEPTION;
            }
            let result = Self::SerializeElement(
                this,
                (*this).isolate_,
                internal_Cast_T_SourceLocation_520_d4b93::<Object, JSAny>(element, SourceLocation::CurrentIfDebug()),
                i as i32,
            );
            if result == Self::SUCCESS {
                continue;
            }
            if result == Self::UNCHANGED {
                // Detect overflow sooner for large sparse arrays.
                if (*this).overflowed_ {
                    Isolate::Throw(
                        (*this).isolate_,
                        Factory::NewInvalidStringLengthError(Isolate::factory((*this).isolate_))
                            .internal_op_deref_const_1a7e3(),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return Self::EXCEPTION;
                }
                Self::AppendCStringLiteral::<5>(this, c"null".as_ptr() as *const [i8; 5]);
            } else {
                return result;
            }
        }
        Self::SUCCESS
    }
}

/// We need to write out at least two characters per array element.
pub const JsonStringifier_SerializeArrayLikeSlow_kMaxSerializableArrayLength: u32 = String_::kMaxLength / 2;

impl JsonStringifier {
    #[inline(always)]
    pub unsafe fn SerializeJSObject(
        this: *mut Self,
        object: Handle<JSObject>,
        key: Handle<Object>,
    ) -> JsonStringifier_Result_ {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        if !(*this).property_list_.base.is_null()
            || !CanFastSerializeJSObject(object.internal_op_deref_const_a21ff(), (*this).isolate_)
        {
            if !(*this).need_stack_ {
                (*this).need_stack_ = true;
                return Self::NEED_STACK;
            }
            let stack_push = Self::StackPush(this, Handle::<Object>::new_T_172::<JSObject>(object), key);
            if stack_push != Self::SUCCESS {
                return stack_push;
            }
            let result = Self::SerializeJSReceiverSlow(
                this,
                DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(object),
            );
            if result != Self::SUCCESS {
                return result;
            }
            Self::StackPop(this);
            return Self::SUCCESS;
        }
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            (*this).isolate_,
        );
        if Map::NumberOfOwnDescriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == 0 {
            Self::AppendCStringLiteral::<3>(this, c"{}".as_ptr() as *const [i8; 3]);
            return Self::SUCCESS;
        }
        let stack_push = Self::StackPush(this, Handle::<Object>::new_T_172::<JSObject>(object), key);
        if stack_push != Self::SUCCESS {
            return stack_push;
        }
        Self::AppendCharacter(this, b'{');
        Self::Indent(this);
        let mut comma = false;
        let mut range_1 = Map::IterateOwnDescriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let mut details = PropertyDetails::Empty(property_cell_type::kNoCell);
                let descriptors = Map::instance_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                let name = DescriptorArray::GetKey(descriptors.op_arrow(), i);
                // TODO(rossberg): Should this throw?
                if !IsString_Tagged_HeapObject(name.base) {
                    break 'next;
                }
                let key_name = internal_handle_T_Isolate_ptr_72_3c72b::<String_>(
                    internal_Cast_T_SourceLocation_520_d1ea1::<Name, String_>(name, SourceLocation::CurrentIfDebug()),
                    (*this).isolate_,
                );
                details = DescriptorArray::GetDetails(descriptors.op_arrow(), i);
                if details.IsDontEnum() {
                    break 'next;
                }
                let mut property = Handle::<JSAny>::new();
                if details.location() == property_location::kField
                    && map.internal_op_deref_const_6bcd5().base.base.op_eq::<1>(
                        HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                            .base
                            .base,
                    )
                {
                    let field_index = FieldIndex::ForDetails(map.internal_op_deref_const_6bcd5(), details);
                    if (*this).replacer_function_.base.is_null() {
                        // If there's no replacer function, read the raw property to avoid
                        // reboxing doubles in mutable boxes.
                        property = internal_handle_T_Isolate_ptr_72_a2e4f::<JSAny>(
                            JSObject::RawFastPropertyAt(object.internal_op_arrow_const_e867b().op_arrow(), field_index),
                            (*this).isolate_,
                        );
                    } else {
                        // Rebox the value if there is a replacer function since it could change
                        // the value in the box.
                        property = JSObject::FastPropertyAt(
                            (*this).isolate_,
                            DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
                            details.representation(),
                            field_index,
                        );
                    }
                } else {
                    if !(*this).need_stack_ {
                        (*this).need_stack_ = true;
                        return Self::NEED_STACK;
                    }
                    if !internal_Cast_T_SourceLocation_520_bf315::<Object, JSAny>(
                        Object::GetPropertyOrElement_DirectHandle_Name(
                            (*this).isolate_,
                            DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(object),
                            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(key_name),
                        ),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .internal_To_T_const_80_722a3(&raw mut property)
                    {
                        return Self::EXCEPTION;
                    }
                }
                // Handle Lazy Closures
                let mut shared = Handle::<SharedFunctionInfo>::new();
                if TryCast_SharedFunctionInfo_JSAny_Handle(property, &raw mut shared) {
                    let mut closure_infos =
                        internal_Tagged_c3d49::<PrototypeSharedClosureInfo, Tagged_HeapObject>::new();
                    if Map::TryGetPrototypeSharedClosureInfo(
                        map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        &raw mut closure_infos,
                    ) {
                        let feedback_cell = DirectHandle::<FeedbackCell>::internal_new_T_Isolate_ptr_439a9(
                            TaggedArrayBase_ebc1::internal_get_u32_const_9340b(
                                PrototypeSharedClosureInfo::closure_feedback_cell_array(closure_infos.op_arrow())
                                    .op_arrow() as *const TaggedArrayBase_ebc1,
                                SharedFunctionInfo::feedback_slot(shared.internal_op_arrow_const_e867b().op_arrow())
                                    as u32,
                            ),
                            (*this).isolate_,
                        );
                        {
                            rt::local!(t_1, Factory_JSFunctionBuilder);
                            Factory_JSFunctionBuilder::ctor(
                                t_1,
                                (*this).isolate_,
                                DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
                                DirectHandle::<Context>::internal_new_T_674_f08ef(
                                    internal_handle_T_Isolate_ptr_72_3c72b::<Context>(
                                        PrototypeSharedClosureInfo::context(closure_infos.op_arrow()),
                                        (*this).isolate_,
                                    ),
                                ),
                            );
                            property = Handle::<JSAny>::new_T_172::<JSFunction>(Factory_JSFunctionBuilder::Build(
                                Factory_JSFunctionBuilder::set_allocation_type(
                                    Factory_JSFunctionBuilder::set_feedback_cell(t_1, feedback_cell),
                                    allocation_type::kYoung,
                                ),
                            ));
                        }
                    } else {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
                let result = Self::SerializeProperty(this, property, comma, key_name);
                if !comma && result == Self::SUCCESS {
                    comma = true;
                }
                if result == Self::EXCEPTION || result == Self::NEED_STACK {
                    return result;
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::Unindent(this);
        if comma {
            Self::NewLine(this);
        }
        Self::AppendCharacter(this, b'}');
        Self::StackPop(this);
        Self::SUCCESS
    }

    pub unsafe fn SerializeJSReceiverSlow(
        this: *mut Self,
        object: DirectHandle<JSReceiver>,
    ) -> JsonStringifier_Result_ {
        let mut contents = DirectHandle::<FixedArray>::internal_new_T_674_f08ef((*this).property_list_);
        if contents.is_null() {
            if !KeyAccumulator::GetKeys_Isolate_ptr(
                (*this).isolate_,
                object,
                key_collection_mode::kOwnOnly,
                ENUMERABLE_STRINGS,
                get_keys_conversion::kConvertToString,
                false,
                false,
            )
            .internal_To_T_const_85_50569(&raw mut contents)
            {
                return Self::EXCEPTION;
            }
        }
        Self::AppendCharacter(this, b'{');
        Self::Indent(this);
        let mut comma = false;
        let contents_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            contents.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        for i in 0..contents_len {
            let key = Handle::<String_>::internal_new_T_Isolate_ptr_8d6f3(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        contents.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                (*this).isolate_,
            );
            let mut property = Handle::<Object>::new();
            if !Object::GetPropertyOrElement_DirectHandle_Name(
                (*this).isolate_,
                DirectHandle::<JSAny>::new_T_669::<JSReceiver>(object),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(key),
            )
            .internal_To_T_const_80_722a3(&raw mut property)
            {
                return Self::EXCEPTION;
            }
            let result = Self::SerializeProperty(
                this,
                internal_Cast_T_SourceLocation_520_d4b93::<Object, JSAny>(property, SourceLocation::CurrentIfDebug()),
                comma,
                key,
            );
            if !comma && result == Self::SUCCESS {
                comma = true;
            }
            if result == Self::EXCEPTION || result == Self::NEED_STACK {
                return result;
            }
        }
        Self::Unindent(this);
        if comma {
            Self::NewLine(this);
        }
        Self::AppendCharacter(this, b'}');
        Self::SUCCESS
    }

    pub unsafe fn SerializeJSProxy(
        this: *mut Self,
        object: Handle<JSProxy>,
        key: Handle<Object>,
    ) -> JsonStringifier_Result_ {
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let stack_push = Self::StackPush(this, Handle::<Object>::new_T_172::<JSProxy>(object), key);
        if stack_push != Self::SUCCESS {
            return stack_push;
        }
        let is_array = Object::IsArray(DirectHandle::<Object>::internal_new_T_674_84c5b::<JSProxy>(object));
        if is_array.v8_IsNothing_const_179c1() {
            return Self::EXCEPTION;
        }
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const is_array) {
            let mut length_object = DirectHandle::<Object>::new();
            if !Object::GetLengthFromArrayLike(
                (*this).isolate_,
                DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                    JSProxy,
                    JSReceiver,
                >(
                    object, SourceLocation::CurrentIfDebug()
                )),
            )
            .internal_To_T_const_289_0bbc7(&raw mut length_object)
            {
                return Self::EXCEPTION;
            }
            let mut length: u32 = 0;
            if !Object::ToUint32(length_object.internal_op_deref_const_1a7e3(), &raw mut length) {
                // Technically, we need to be able to handle lengths outside the
                // uint32_t range. However, we would run into string size overflow
                // if we tried to stringify such an array.
                Isolate::Throw(
                    (*this).isolate_,
                    Factory::NewInvalidStringLengthError(Isolate::factory((*this).isolate_))
                        .internal_op_deref_const_1a7e3(),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Self::EXCEPTION;
            }
            Self::AppendCharacter(this, b'[');
            Self::Indent(this);
            let result = Self::SerializeArrayLikeSlow(
                this,
                DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSProxy>(object),
                0,
                length,
            );
            if result != Self::SUCCESS {
                return result;
            }
            Self::Unindent(this);
            if length > 0 {
                Self::NewLine(this);
            }
            Self::AppendCharacter(this, b']');
        } else {
            let result = Self::SerializeJSReceiverSlow(
                this,
                DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSProxy>(object),
            );
            if result != Self::SUCCESS {
                return result;
            }
        }
        Self::StackPop(this);
        Self::SUCCESS
    }

    /// Returns whether any escape sequences were used.
    #[inline(always)]
    pub unsafe fn SerializeStringUnchecked__u8_u8_0(
        src: base_Vector_d161b<u8>,
        dest: *mut JsonStringifier_NoExtendBuilder<u8>,
    ) -> bool {
        // Assert that base::uc16 character is not truncated down to 8 bit.
        // The <base::uc16, char> version of this method must not be called.
        let mut required_escaping = false;
        let mut uncopied_src_index: usize = 0; // Index of first char not copied yet.
        let mut i: usize = 0;
        while i < src.size() {
            let c = *src.op_index(i);
            if !DoNotEscape_u8(c) {
                if size_of::<u8>() != 1 && base_IsInRange_T_T_T_20_971a3(c, 0, 255) {
                    // The current character is a surrogate.
                    required_escaping = true;
                    JsonStringifier_NoExtendBuilder::<u8>::internal_AppendSubstring_u8_u8_ptr_usize_usize_315_94b6e(
                        dest,
                        src.data(),
                        uncopied_src_index,
                        i,
                    );
                    rt::local!(double_to_radix_chars, [i8; kDoubleToRadixMaxChars as usize]);
                    let double_to_radix_buffer = base_ArrayVector_T_243_ac2ff::<i8, 2200>(double_to_radix_chars);
                    if c as i32 <= 0xDBFF {
                        // The current character is a leading surrogate.
                        if i.wrapping_add(1) < src.size() {
                            // There is a next character.
                            let next = *src.op_index(i.wrapping_add(1));
                            if base_IsInRange_T_T_T_20_971a3(next, 0, 255) {
                                // The next character is a trailing surrogate, meaning this is a
                                // surrogate pair.
                                JsonStringifier_NoExtendBuilder::<u8>::Append(dest, c);
                                JsonStringifier_NoExtendBuilder::<u8>::Append(dest, next);
                                i = i.wrapping_add(1);
                            } else {
                                // The next character is not a trailing surrogate. Thus, the
                                // current character is a lone leading surrogate.
                                JsonStringifier_NoExtendBuilder::<u8>::internal_AppendCString_i8_ptr_ae7b3(
                                    dest,
                                    c"\\u".as_ptr(),
                                );
                                let hex = DoubleToRadixStringView(c as f64, 16, double_to_radix_buffer);
                                JsonStringifier_NoExtendBuilder::<u8>::internal_AppendString_string_view_d8f75(
                                    dest, hex,
                                );
                            }
                        } else {
                            // There is no next character. Thus, the current character is a lone
                            // leading surrogate.
                            JsonStringifier_NoExtendBuilder::<u8>::internal_AppendCString_i8_ptr_ae7b3(
                                dest,
                                c"\\u".as_ptr(),
                            );
                            let hex = DoubleToRadixStringView(c as f64, 16, double_to_radix_buffer);
                            JsonStringifier_NoExtendBuilder::<u8>::internal_AppendString_string_view_d8f75(dest, hex);
                        }
                    } else {
                        // The current character is a lone trailing surrogate. (If it had been
                        // preceded by a leading surrogate, we would've ended up in the other
                        // branch earlier on, and the current character would've been handled
                        // as part of the surrogate pair already.)
                        JsonStringifier_NoExtendBuilder::<u8>::internal_AppendCString_i8_ptr_ae7b3(
                            dest,
                            c"\\u".as_ptr(),
                        );
                        let hex = DoubleToRadixStringView(c as f64, 16, double_to_radix_buffer);
                        JsonStringifier_NoExtendBuilder::<u8>::internal_AppendString_string_view_d8f75(dest, hex);
                    }
                    uncopied_src_index = i.wrapping_add(1);
                } else {
                    required_escaping = true;
                    JsonStringifier_NoExtendBuilder::<u8>::internal_AppendSubstring_u8_u8_ptr_usize_usize_315_94b6e(
                        dest,
                        src.data(),
                        uncopied_src_index,
                        i,
                    );
                    JsonStringifier_NoExtendBuilder::<u8>::internal_AppendCString_i8_ptr_ae7b3(
                        dest,
                        (*JsonEscapeTable.p()).offset((c as i32).wrapping_mul(kJsonEscapeTableEntrySize) as isize),
                    );
                    uncopied_src_index = i.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
        JsonStringifier_NoExtendBuilder::<u8>::internal_AppendSubstring_u8_u8_ptr_usize_usize_315_94b6e(
            dest,
            src.data(),
            uncopied_src_index,
            src.size(),
        );
        required_escaping
    }

    #[inline(always)]
    pub unsafe fn SerializeStringUnchecked__u8_u8_1(
        src: base_Vector_d161b<u8>,
        dest: *mut JsonStringifier_NoExtendBuilder<u8>,
    ) -> bool {
        // Assert that base::uc16 character is not truncated down to 8 bit.
        // The <base::uc16, char> version of this method must not be called.
        let required_escaping = false;
        let uncopied_src_index: usize = 0; // Index of first char not copied yet.
        let mut i: usize = 0;
        while i < src.size() {
            src.op_index(i);
            i = i.wrapping_add(1);
        }
        JsonStringifier_NoExtendBuilder::<u8>::internal_AppendSubstring_u8_u8_ptr_usize_usize_315_94b6e(
            dest,
            src.data(),
            uncopied_src_index,
            src.size(),
        );
        required_escaping
    }

    #[inline(always)]
    pub unsafe fn SerializeStringUnchecked__u8_u16_0(
        src: base_Vector_d161b<u8>,
        dest: *mut JsonStringifier_NoExtendBuilder<u16>,
    ) -> bool {
        // Assert that base::uc16 character is not truncated down to 8 bit.
        // The <base::uc16, char> version of this method must not be called.
        let mut required_escaping = false;
        let mut uncopied_src_index: usize = 0; // Index of first char not copied yet.
        let mut i: usize = 0;
        while i < src.size() {
            let c = *src.op_index(i);
            if !DoNotEscape_u8(c) {
                if size_of::<u8>() != 1 && base_IsInRange_T_T_T_20_971a3(c, 0, 255) {
                    // The current character is a surrogate.
                    required_escaping = true;
                    JsonStringifier_NoExtendBuilder::<u16>::internal_AppendSubstring_u8_u8_ptr_usize_usize_315_47454(
                        dest,
                        src.data(),
                        uncopied_src_index,
                        i,
                    );
                    rt::local!(double_to_radix_chars, [i8; kDoubleToRadixMaxChars as usize]);
                    let double_to_radix_buffer = base_ArrayVector_T_243_ac2ff::<i8, 2200>(double_to_radix_chars);
                    if c as i32 <= 0xDBFF {
                        // The current character is a leading surrogate.
                        if i.wrapping_add(1) < src.size() {
                            // There is a next character.
                            let next = *src.op_index(i.wrapping_add(1));
                            if base_IsInRange_T_T_T_20_971a3(next, 0, 255) {
                                // The next character is a trailing surrogate, meaning this is a
                                // surrogate pair.
                                JsonStringifier_NoExtendBuilder::<u16>::Append(dest, c as u16);
                                JsonStringifier_NoExtendBuilder::<u16>::Append(dest, next as u16);
                                i = i.wrapping_add(1);
                            } else {
                                // The next character is not a trailing surrogate. Thus, the
                                // current character is a lone leading surrogate.
                                JsonStringifier_NoExtendBuilder::<u16>::internal_AppendCString_i8_ptr_cc7b2(
                                    dest,
                                    c"\\u".as_ptr(),
                                );
                                let hex = DoubleToRadixStringView(c as f64, 16, double_to_radix_buffer);
                                JsonStringifier_NoExtendBuilder::<u16>::internal_AppendString_string_view_e72a1(
                                    dest, hex,
                                );
                            }
                        } else {
                            // There is no next character. Thus, the current character is a lone
                            // leading surrogate.
                            JsonStringifier_NoExtendBuilder::<u16>::internal_AppendCString_i8_ptr_cc7b2(
                                dest,
                                c"\\u".as_ptr(),
                            );
                            let hex = DoubleToRadixStringView(c as f64, 16, double_to_radix_buffer);
                            JsonStringifier_NoExtendBuilder::<u16>::internal_AppendString_string_view_e72a1(dest, hex);
                        }
                    } else {
                        // The current character is a lone trailing surrogate. (If it had been
                        // preceded by a leading surrogate, we would've ended up in the other
                        // branch earlier on, and the current character would've been handled
                        // as part of the surrogate pair already.)
                        JsonStringifier_NoExtendBuilder::<u16>::internal_AppendCString_i8_ptr_cc7b2(
                            dest,
                            c"\\u".as_ptr(),
                        );
                        let hex = DoubleToRadixStringView(c as f64, 16, double_to_radix_buffer);
                        JsonStringifier_NoExtendBuilder::<u16>::internal_AppendString_string_view_e72a1(dest, hex);
                    }
                    uncopied_src_index = i.wrapping_add(1);
                } else {
                    required_escaping = true;
                    JsonStringifier_NoExtendBuilder::<u16>::internal_AppendSubstring_u8_u8_ptr_usize_usize_315_47454(
                        dest,
                        src.data(),
                        uncopied_src_index,
                        i,
                    );
                    JsonStringifier_NoExtendBuilder::<u16>::internal_AppendCString_i8_ptr_cc7b2(
                        dest,
                        (*JsonEscapeTable.p()).offset((c as i32).wrapping_mul(kJsonEscapeTableEntrySize) as isize),
                    );
                    uncopied_src_index = i.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
        JsonStringifier_NoExtendBuilder::<u16>::internal_AppendSubstring_u8_u8_ptr_usize_usize_315_47454(
            dest,
            src.data(),
            uncopied_src_index,
            src.size(),
        );
        required_escaping
    }

    #[inline(always)]
    pub unsafe fn SerializeStringUnchecked__u8_u16_1(
        src: base_Vector_d161b<u8>,
        dest: *mut JsonStringifier_NoExtendBuilder<u16>,
    ) -> bool {
        // Assert that base::uc16 character is not truncated down to 8 bit.
        // The <base::uc16, char> version of this method must not be called.
        let required_escaping = false;
        let uncopied_src_index: usize = 0; // Index of first char not copied yet.
        let mut i: usize = 0;
        while i < src.size() {
            src.op_index(i);
            i = i.wrapping_add(1);
        }
        JsonStringifier_NoExtendBuilder::<u16>::internal_AppendSubstring_u8_u8_ptr_usize_usize_315_47454(
            dest,
            src.data(),
            uncopied_src_index,
            src.size(),
        );
        required_escaping
    }

    #[inline(always)]
    pub unsafe fn SerializeStringUnchecked__u16_u16_0(
        src: base_Vector_d161b<u16>,
        dest: *mut JsonStringifier_NoExtendBuilder<u16>,
    ) -> bool {
        // Assert that base::uc16 character is not truncated down to 8 bit.
        // The <base::uc16, char> version of this method must not be called.
        let mut required_escaping = false;
        let mut uncopied_src_index: usize = 0; // Index of first char not copied yet.
        let mut i: usize = 0;
        while i < src.size() {
            let c = *src.op_index(i);
            if !DoNotEscape_u16(c) {
                if size_of::<u16>() != 1 && base_IsInRange_T_T_T_20_87e67(c, 0xD800, 0xDFFF) {
                    // The current character is a surrogate.
                    required_escaping = true;
                    JsonStringifier_NoExtendBuilder::<u16>::AppendSubstring_u16(
                        dest,
                        src.data(),
                        uncopied_src_index,
                        i,
                    );
                    rt::local!(double_to_radix_chars, [i8; kDoubleToRadixMaxChars as usize]);
                    let double_to_radix_buffer = base_ArrayVector_T_243_ac2ff::<i8, 2200>(double_to_radix_chars);
                    if c <= 0xDBFF {
                        // The current character is a leading surrogate.
                        if i.wrapping_add(1) < src.size() {
                            // There is a next character.
                            let next = *src.op_index(i.wrapping_add(1));
                            if base_IsInRange_T_T_T_20_87e67(next, 0xDC00, 0xDFFF) {
                                // The next character is a trailing surrogate, meaning this is a
                                // surrogate pair.
                                JsonStringifier_NoExtendBuilder::<u16>::Append(dest, c);
                                JsonStringifier_NoExtendBuilder::<u16>::Append(dest, next);
                                i = i.wrapping_add(1);
                            } else {
                                // The next character is not a trailing surrogate. Thus, the
                                // current character is a lone leading surrogate.
                                JsonStringifier_NoExtendBuilder::<u16>::internal_AppendCString_i8_ptr_cc7b2(
                                    dest,
                                    c"\\u".as_ptr(),
                                );
                                let hex = DoubleToRadixStringView(c as f64, 16, double_to_radix_buffer);
                                JsonStringifier_NoExtendBuilder::<u16>::internal_AppendString_string_view_e72a1(
                                    dest, hex,
                                );
                            }
                        } else {
                            // There is no next character. Thus, the current character is a lone
                            // leading surrogate.
                            JsonStringifier_NoExtendBuilder::<u16>::internal_AppendCString_i8_ptr_cc7b2(
                                dest,
                                c"\\u".as_ptr(),
                            );
                            let hex = DoubleToRadixStringView(c as f64, 16, double_to_radix_buffer);
                            JsonStringifier_NoExtendBuilder::<u16>::internal_AppendString_string_view_e72a1(dest, hex);
                        }
                    } else {
                        // The current character is a lone trailing surrogate. (If it had been
                        // preceded by a leading surrogate, we would've ended up in the other
                        // branch earlier on, and the current character would've been handled
                        // as part of the surrogate pair already.)
                        JsonStringifier_NoExtendBuilder::<u16>::internal_AppendCString_i8_ptr_cc7b2(
                            dest,
                            c"\\u".as_ptr(),
                        );
                        let hex = DoubleToRadixStringView(c as f64, 16, double_to_radix_buffer);
                        JsonStringifier_NoExtendBuilder::<u16>::internal_AppendString_string_view_e72a1(dest, hex);
                    }
                    uncopied_src_index = i.wrapping_add(1);
                } else {
                    required_escaping = true;
                    JsonStringifier_NoExtendBuilder::<u16>::AppendSubstring_u16(
                        dest,
                        src.data(),
                        uncopied_src_index,
                        i,
                    );
                    JsonStringifier_NoExtendBuilder::<u16>::internal_AppendCString_i8_ptr_cc7b2(
                        dest,
                        (*JsonEscapeTable.p()).offset((c as i32).wrapping_mul(kJsonEscapeTableEntrySize) as isize),
                    );
                    uncopied_src_index = i.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
        JsonStringifier_NoExtendBuilder::<u16>::AppendSubstring_u16(dest, src.data(), uncopied_src_index, src.size());
        required_escaping
    }

    #[inline(always)]
    pub unsafe fn SerializeStringUnchecked__u16_u16_1(
        src: base_Vector_d161b<u16>,
        dest: *mut JsonStringifier_NoExtendBuilder<u16>,
    ) -> bool {
        // Assert that base::uc16 character is not truncated down to 8 bit.
        // The <base::uc16, char> version of this method must not be called.
        let required_escaping = false;
        let uncopied_src_index: usize = 0; // Index of first char not copied yet.
        let mut i: usize = 0;
        while i < src.size() {
            src.op_index(i);
            i = i.wrapping_add(1);
        }
        JsonStringifier_NoExtendBuilder::<u16>::AppendSubstring_u16(dest, src.data(), uncopied_src_index, src.size());
        required_escaping
    }

    /// Returns whether any escape sequences were used.
    #[inline(always)]
    pub unsafe fn SerializeString__u8_u8_0(
        this: *mut Self,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        let mut required_escaping = false;
        Self::Append_u8::<u8>(this, b'"');
        // We might be able to fit the whole escaped string in the current string
        // part, or we might need to allocate.
        let vector = String_::GetCharVector_u8(string.op_arrow(), no_gc);
        if Self::EscapedLengthIfCurrentPartFits(this, vector.size()) {
            let mut no_extend = JsonStringifier_NoExtendBuilder::<u8>::new(
                ((*this).part_ptr_ as *mut u8).add((*this).current_index_),
                &raw mut (*this).current_index_,
            );
            let _no_extend = rt::guard(&raw mut no_extend);
            required_escaping = Self::SerializeStringUnchecked__u8_u8_0(vector, &raw mut no_extend);
        } else {
            let mut uncopied_src_index: usize = 0; // Index of first char not copied yet.
            let mut i: usize = 0;
            while i < vector.size() {
                let c = *vector.at(i);
                if !DoNotEscape_u8(c) {
                    if size_of::<u8>() != 1 && base_IsInRange_T_T_T_20_971a3(c, 0, 255) {
                        // The current character is a surrogate.
                        required_escaping = true;
                        Self::AppendSubstring_u8(this, vector.data(), uncopied_src_index, i);
                        rt::local!(double_to_radix_chars, [i8; kDoubleToRadixMaxChars as usize]);
                        let double_to_radix_buffer = base_ArrayVector_T_243_ac2ff::<i8, 2200>(double_to_radix_chars);
                        if c as i32 <= 0xDBFF {
                            // The current character is a leading surrogate.
                            if i.wrapping_add(1) < vector.size() {
                                // There is a next character.
                                let next = *vector.at(i.wrapping_add(1));
                                if base_IsInRange_T_T_T_20_971a3(next, 0, 255) {
                                    // The next character is a trailing surrogate, meaning this is a
                                    // surrogate pair.
                                    Self::Append_u8::<u8>(this, c);
                                    Self::Append_u8::<u8>(this, next);
                                    i = i.wrapping_add(1);
                                } else {
                                    // The next character is not a trailing surrogate. Thus, the
                                    // current character is a lone leading surrogate.
                                    Self::AppendCStringLiteral::<3>(this, c"\\u".as_ptr() as *const [i8; 3]);
                                    let hex = DoubleToRadixStringView(c as f64, 16, double_to_radix_buffer);
                                    Self::AppendString_i8(this, hex);
                                }
                            } else {
                                // There is no next character. Thus, the current character is a
                                // lone leading surrogate.
                                Self::AppendCStringLiteral::<3>(this, c"\\u".as_ptr() as *const [i8; 3]);
                                let hex = DoubleToRadixStringView(c as f64, 16, double_to_radix_buffer);
                                Self::AppendString_i8(this, hex);
                            }
                        } else {
                            // The current character is a lone trailing surrogate. (If it had
                            // been preceded by a leading surrogate, we would've ended up in the
                            // other branch earlier on, and the current character would've been
                            // handled as part of the surrogate pair already.)
                            Self::AppendCStringLiteral::<3>(this, c"\\u".as_ptr() as *const [i8; 3]);
                            let hex = DoubleToRadixStringView(c as f64, 16, double_to_radix_buffer);
                            Self::AppendString_i8(this, hex);
                        }
                        uncopied_src_index = i.wrapping_add(1);
                    } else {
                        required_escaping = true;
                        Self::AppendSubstring_u8(this, vector.data(), uncopied_src_index, i);
                        Self::AppendCString_i8(
                            this,
                            (*JsonEscapeTable.p()).offset((c as i32).wrapping_mul(kJsonEscapeTableEntrySize) as isize),
                        );
                        uncopied_src_index = i.wrapping_add(1);
                    }
                }
                i = i.wrapping_add(1);
            }
            Self::AppendSubstring_u8(this, vector.data(), uncopied_src_index, vector.size());
        }
        Self::Append_u8::<u8>(this, b'"');
        required_escaping
    }

    #[inline(always)]
    pub unsafe fn SerializeString__u8_u8_1(
        this: *mut Self,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        let mut required_escaping = false;
        // We might be able to fit the whole escaped string in the current string
        // part, or we might need to allocate.
        let vector = String_::GetCharVector_u8(string.op_arrow(), no_gc);
        if Self::EscapedLengthIfCurrentPartFits(this, vector.size()) {
            let mut no_extend = JsonStringifier_NoExtendBuilder::<u8>::new(
                ((*this).part_ptr_ as *mut u8).add((*this).current_index_),
                &raw mut (*this).current_index_,
            );
            let _no_extend = rt::guard(&raw mut no_extend);
            required_escaping = Self::SerializeStringUnchecked__u8_u8_1(vector, &raw mut no_extend);
        } else {
            let uncopied_src_index: usize = 0; // Index of first char not copied yet.
            let mut i: usize = 0;
            while i < vector.size() {
                vector.at(i);
                i = i.wrapping_add(1);
            }
            Self::AppendSubstring_u8(this, vector.data(), uncopied_src_index, vector.size());
        }
        required_escaping
    }

    #[inline(always)]
    pub unsafe fn SerializeString__u8_u16_0(
        this: *mut Self,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        let mut required_escaping = false;
        Self::Append_u8::<u16>(this, b'"');
        // We might be able to fit the whole escaped string in the current string
        // part, or we might need to allocate.
        let vector = String_::GetCharVector_u8(string.op_arrow(), no_gc);
        if Self::EscapedLengthIfCurrentPartFits(this, vector.size()) {
            let mut no_extend = JsonStringifier_NoExtendBuilder::<u16>::new(
                ((*this).part_ptr_ as *mut u16).add((*this).current_index_),
                &raw mut (*this).current_index_,
            );
            let _no_extend = rt::guard(&raw mut no_extend);
            required_escaping = Self::SerializeStringUnchecked__u8_u16_0(vector, &raw mut no_extend);
        } else {
            let mut uncopied_src_index: usize = 0; // Index of first char not copied yet.
            let mut i: usize = 0;
            while i < vector.size() {
                let c = *vector.at(i);
                if !DoNotEscape_u8(c) {
                    if size_of::<u8>() != 1 && base_IsInRange_T_T_T_20_971a3(c, 0, 255) {
                        // The current character is a surrogate.
                        required_escaping = true;
                        Self::AppendSubstring_u8(this, vector.data(), uncopied_src_index, i);
                        rt::local!(double_to_radix_chars, [i8; kDoubleToRadixMaxChars as usize]);
                        let double_to_radix_buffer = base_ArrayVector_T_243_ac2ff::<i8, 2200>(double_to_radix_chars);
                        if c as i32 <= 0xDBFF {
                            // The current character is a leading surrogate.
                            if i.wrapping_add(1) < vector.size() {
                                // There is a next character.
                                let next = *vector.at(i.wrapping_add(1));
                                if base_IsInRange_T_T_T_20_971a3(next, 0, 255) {
                                    // The next character is a trailing surrogate, meaning this is a
                                    // surrogate pair.
                                    Self::Append_u8::<u16>(this, c);
                                    Self::Append_u8::<u16>(this, next);
                                    i = i.wrapping_add(1);
                                } else {
                                    // The next character is not a trailing surrogate. Thus, the
                                    // current character is a lone leading surrogate.
                                    Self::AppendCStringLiteral::<3>(this, c"\\u".as_ptr() as *const [i8; 3]);
                                    let hex = DoubleToRadixStringView(c as f64, 16, double_to_radix_buffer);
                                    Self::AppendString_i8(this, hex);
                                }
                            } else {
                                // There is no next character. Thus, the current character is a
                                // lone leading surrogate.
                                Self::AppendCStringLiteral::<3>(this, c"\\u".as_ptr() as *const [i8; 3]);
                                let hex = DoubleToRadixStringView(c as f64, 16, double_to_radix_buffer);
                                Self::AppendString_i8(this, hex);
                            }
                        } else {
                            // The current character is a lone trailing surrogate. (If it had
                            // been preceded by a leading surrogate, we would've ended up in the
                            // other branch earlier on, and the current character would've been
                            // handled as part of the surrogate pair already.)
                            Self::AppendCStringLiteral::<3>(this, c"\\u".as_ptr() as *const [i8; 3]);
                            let hex = DoubleToRadixStringView(c as f64, 16, double_to_radix_buffer);
                            Self::AppendString_i8(this, hex);
                        }
                        uncopied_src_index = i.wrapping_add(1);
                    } else {
                        required_escaping = true;
                        Self::AppendSubstring_u8(this, vector.data(), uncopied_src_index, i);
                        Self::AppendCString_i8(
                            this,
                            (*JsonEscapeTable.p()).offset((c as i32).wrapping_mul(kJsonEscapeTableEntrySize) as isize),
                        );
                        uncopied_src_index = i.wrapping_add(1);
                    }
                }
                i = i.wrapping_add(1);
            }
            Self::AppendSubstring_u8(this, vector.data(), uncopied_src_index, vector.size());
        }
        Self::Append_u8::<u16>(this, b'"');
        required_escaping
    }

    #[inline(always)]
    pub unsafe fn SerializeString__u8_u16_1(
        this: *mut Self,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        let mut required_escaping = false;
        // We might be able to fit the whole escaped string in the current string
        // part, or we might need to allocate.
        let vector = String_::GetCharVector_u8(string.op_arrow(), no_gc);
        if Self::EscapedLengthIfCurrentPartFits(this, vector.size()) {
            let mut no_extend = JsonStringifier_NoExtendBuilder::<u16>::new(
                ((*this).part_ptr_ as *mut u16).add((*this).current_index_),
                &raw mut (*this).current_index_,
            );
            let _no_extend = rt::guard(&raw mut no_extend);
            required_escaping = Self::SerializeStringUnchecked__u8_u16_1(vector, &raw mut no_extend);
        } else {
            let uncopied_src_index: usize = 0; // Index of first char not copied yet.
            let mut i: usize = 0;
            while i < vector.size() {
                vector.at(i);
                i = i.wrapping_add(1);
            }
            Self::AppendSubstring_u8(this, vector.data(), uncopied_src_index, vector.size());
        }
        required_escaping
    }

    #[inline(always)]
    pub unsafe fn SerializeString__u16_u16_0(
        this: *mut Self,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        let mut required_escaping = false;
        Self::Append_u8::<u16>(this, b'"');
        // We might be able to fit the whole escaped string in the current string
        // part, or we might need to allocate.
        let vector = String_::GetCharVector_u16(string.op_arrow(), no_gc);
        if Self::EscapedLengthIfCurrentPartFits(this, vector.size()) {
            let mut no_extend = JsonStringifier_NoExtendBuilder::<u16>::new(
                ((*this).part_ptr_ as *mut u16).add((*this).current_index_),
                &raw mut (*this).current_index_,
            );
            let _no_extend = rt::guard(&raw mut no_extend);
            required_escaping = Self::SerializeStringUnchecked__u16_u16_0(vector, &raw mut no_extend);
        } else {
            let mut uncopied_src_index: usize = 0; // Index of first char not copied yet.
            let mut i: usize = 0;
            while i < vector.size() {
                let c = *vector.at(i);
                if !DoNotEscape_u16(c) {
                    if size_of::<u16>() != 1 && base_IsInRange_T_T_T_20_87e67(c, 0xD800, 0xDFFF) {
                        // The current character is a surrogate.
                        required_escaping = true;
                        Self::AppendSubstring_u16(this, vector.data(), uncopied_src_index, i);
                        rt::local!(double_to_radix_chars, [i8; kDoubleToRadixMaxChars as usize]);
                        let double_to_radix_buffer = base_ArrayVector_T_243_ac2ff::<i8, 2200>(double_to_radix_chars);
                        if c <= 0xDBFF {
                            // The current character is a leading surrogate.
                            if i.wrapping_add(1) < vector.size() {
                                // There is a next character.
                                let next = *vector.at(i.wrapping_add(1));
                                if base_IsInRange_T_T_T_20_87e67(next, 0xDC00, 0xDFFF) {
                                    // The next character is a trailing surrogate, meaning this is a
                                    // surrogate pair.
                                    Self::Append_u16::<u16>(this, c);
                                    Self::Append_u16::<u16>(this, next);
                                    i = i.wrapping_add(1);
                                } else {
                                    // The next character is not a trailing surrogate. Thus, the
                                    // current character is a lone leading surrogate.
                                    Self::AppendCStringLiteral::<3>(this, c"\\u".as_ptr() as *const [i8; 3]);
                                    let hex = DoubleToRadixStringView(c as f64, 16, double_to_radix_buffer);
                                    Self::AppendString_i8(this, hex);
                                }
                            } else {
                                // There is no next character. Thus, the current character is a
                                // lone leading surrogate.
                                Self::AppendCStringLiteral::<3>(this, c"\\u".as_ptr() as *const [i8; 3]);
                                let hex = DoubleToRadixStringView(c as f64, 16, double_to_radix_buffer);
                                Self::AppendString_i8(this, hex);
                            }
                        } else {
                            // The current character is a lone trailing surrogate. (If it had
                            // been preceded by a leading surrogate, we would've ended up in the
                            // other branch earlier on, and the current character would've been
                            // handled as part of the surrogate pair already.)
                            Self::AppendCStringLiteral::<3>(this, c"\\u".as_ptr() as *const [i8; 3]);
                            let hex = DoubleToRadixStringView(c as f64, 16, double_to_radix_buffer);
                            Self::AppendString_i8(this, hex);
                        }
                        uncopied_src_index = i.wrapping_add(1);
                    } else {
                        required_escaping = true;
                        Self::AppendSubstring_u16(this, vector.data(), uncopied_src_index, i);
                        Self::AppendCString_i8(
                            this,
                            (*JsonEscapeTable.p()).offset((c as i32).wrapping_mul(kJsonEscapeTableEntrySize) as isize),
                        );
                        uncopied_src_index = i.wrapping_add(1);
                    }
                }
                i = i.wrapping_add(1);
            }
            Self::AppendSubstring_u16(this, vector.data(), uncopied_src_index, vector.size());
        }
        Self::Append_u8::<u16>(this, b'"');
        required_escaping
    }

    #[inline(always)]
    pub unsafe fn SerializeString__u16_u16_1(
        this: *mut Self,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        let mut required_escaping = false;
        // We might be able to fit the whole escaped string in the current string
        // part, or we might need to allocate.
        let vector = String_::GetCharVector_u16(string.op_arrow(), no_gc);
        if Self::EscapedLengthIfCurrentPartFits(this, vector.size()) {
            let mut no_extend = JsonStringifier_NoExtendBuilder::<u16>::new(
                ((*this).part_ptr_ as *mut u16).add((*this).current_index_),
                &raw mut (*this).current_index_,
            );
            let _no_extend = rt::guard(&raw mut no_extend);
            required_escaping = Self::SerializeStringUnchecked__u16_u16_1(vector, &raw mut no_extend);
        } else {
            let uncopied_src_index: usize = 0; // Index of first char not copied yet.
            let mut i: usize = 0;
            while i < vector.size() {
                vector.at(i);
                i = i.wrapping_add(1);
            }
            Self::AppendSubstring_u16(this, vector.data(), uncopied_src_index, vector.size());
        }
        required_escaping
    }

    /// Tries to do fast-path serialization for a property key, and returns whether
    /// it was successful.
    pub unsafe fn TrySerializeSimplePropertyKey_u8(
        this: *mut Self,
        key: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        let roots = ReadOnlyRoots::new_Isolate_ptr((*this).isolate_);
        if HeapObject::map(key.op_arrow() as *const HeapObject)
            .base
            .base
            .op_ne::<1>(roots.internalized_one_byte_string_map().base.base.base)
        {
            return false;
        }
        if !JsonStringifier_SimplePropertyKeyCache::Contains(&raw mut (*this).key_cache_, key) {
            return false;
        }
        let length = String_::length(key.op_arrow()) as usize;
        // CopyChars has fast paths for small integer lengths, and is generally a
        // little faster if we round the length up to the nearest 4. This is still
        // within the bounds of the object on the heap, because object alignment is
        // never less than 4 for any build configuration.
        let kRounding: i32 = 4;
        let copy_length = RoundUp_usize(length, kRounding as isize);
        // Add three for the quote marks and colon, to determine how much output space
        // is needed. We might actually require a little less output space than this,
        // depending on how much rounding happened above, but it's more important to
        // compute the requirement quickly than to be precise.
        let required_length = copy_length.wrapping_add(3);
        if !Self::CurrentPartCanFit(this, required_length) {
            return false;
        }
        let mut no_extend = JsonStringifier_NoExtendBuilder::<u8>::new(
            ((*this).part_ptr_ as *mut u8).add((*this).current_index_),
            &raw mut (*this).current_index_,
        );
        let _no_extend = rt::guard(&raw mut no_extend);
        JsonStringifier_NoExtendBuilder::<u8>::Append(&raw mut no_extend, b'"');
        let chars = base_Vector_d161b::<u8>::new_T_usize(
            SeqOneByteString::GetChars(
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, SeqOneByteString>(
                    key,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                *no_gc,
            ),
            copy_length,
        );
        JsonStringifier_NoExtendBuilder::<u8>::internal_AppendChars_Vector_const_u8_usize_db62c(
            &raw mut no_extend,
            chars,
            length,
        );
        JsonStringifier_NoExtendBuilder::<u8>::Append(&raw mut no_extend, b'"');
        JsonStringifier_NoExtendBuilder::<u8>::Append(&raw mut no_extend, b':');
        true
    }

    pub unsafe fn TrySerializeSimplePropertyKey_u16(
        this: *mut Self,
        key: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        let roots = ReadOnlyRoots::new_Isolate_ptr((*this).isolate_);
        if HeapObject::map(key.op_arrow() as *const HeapObject)
            .base
            .base
            .op_ne::<1>(roots.internalized_one_byte_string_map().base.base.base)
        {
            return false;
        }
        if !JsonStringifier_SimplePropertyKeyCache::Contains(&raw mut (*this).key_cache_, key) {
            return false;
        }
        let length = String_::length(key.op_arrow()) as usize;
        let copy_length = length;
        // Add three for the quote marks and colon, to determine how much output space
        // is needed. We might actually require a little less output space than this,
        // depending on how much rounding happened above, but it's more important to
        // compute the requirement quickly than to be precise.
        let required_length = copy_length.wrapping_add(3);
        if !Self::CurrentPartCanFit(this, required_length) {
            return false;
        }
        let mut no_extend = JsonStringifier_NoExtendBuilder::<u16>::new(
            ((*this).part_ptr_ as *mut u16).add((*this).current_index_),
            &raw mut (*this).current_index_,
        );
        let _no_extend = rt::guard(&raw mut no_extend);
        JsonStringifier_NoExtendBuilder::<u16>::Append(&raw mut no_extend, b'"' as u16);
        let chars = base_Vector_d161b::<u8>::new_T_usize(
            SeqOneByteString::GetChars(
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, SeqOneByteString>(
                    key,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                *no_gc,
            ),
            copy_length,
        );
        JsonStringifier_NoExtendBuilder::<u16>::internal_AppendChars_Vector_const_u8_usize_2c7dc(
            &raw mut no_extend,
            chars,
            length,
        );
        JsonStringifier_NoExtendBuilder::<u16>::Append(&raw mut no_extend, b'"' as u16);
        JsonStringifier_NoExtendBuilder::<u16>::Append(&raw mut no_extend, b':' as u16);
        true
    }

    #[inline(always)]
    pub unsafe fn NewLine(this: *mut Self) {
        if (*this).gap_.is_null() {
            return;
        }
        Self::NewLineOutline(this);
    }

    #[inline(never)]
    pub unsafe fn NewLineOutline(this: *mut Self) {
        Self::AppendCharacter(this, b'\n');
        let mut i: i32 = 0;
        while i < (*this).indent_ {
            Self::AppendCString_u16(this, (*this).gap_);
            i = i.wrapping_add(1);
        }
    }

    #[inline(always)]
    pub unsafe fn Separator(this: *mut Self, first: bool) {
        if !first {
            Self::AppendCharacter(this, b',');
        }
        Self::NewLine(this);
    }

    #[inline(always)]
    pub unsafe fn SerializeDeferredKey(this: *mut Self, deferred_comma: bool, deferred_key: Handle<Object>) {
        Self::Separator(this, !deferred_comma);
        let string_key =
            internal_Cast_T_SourceLocation_520_d4b93::<Object, String_>(deferred_key, SourceLocation::CurrentIfDebug());
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let wrote_simple: bool = if (*this).encoding_ == String_::ONE_BYTE_ENCODING {
            Self::TrySerializeSimplePropertyKey_u8(this, string_key.internal_op_deref_const_a21ff(), &raw const no_gc)
        } else {
            Self::TrySerializeSimplePropertyKey_u16(this, string_key.internal_op_deref_const_a21ff(), &raw const no_gc)
        };
        if !wrote_simple {
            let required_escaping = Self::SerializeString_0(this, string_key);
            if !required_escaping {
                JsonStringifier_SimplePropertyKeyCache::TryInsert(
                    &raw mut (*this).key_cache_,
                    string_key.internal_op_deref_const_a21ff(),
                );
            }
            Self::AppendCharacter(this, b':');
        }
        if !(*this).gap_.is_null() {
            Self::AppendCharacter(this, b' ');
        }
    }

    /// Returns whether any escape sequences were used.
    pub unsafe fn SerializeString_0(this: *mut Self, mut object: Handle<String_>) -> bool {
        object = String_::Flatten_String__Handle((*this).isolate_, object, allocation_type::kYoung);
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let string = object.internal_op_deref_const_a21ff();
        if (*this).encoding_ == String_::ONE_BYTE_ENCODING {
            if String_::IsOneByteRepresentationUnderneath(string) {
                return Self::SerializeString__u8_u8_0(this, string, &raw const no_gc);
            } else {
                Self::ChangeEncoding(this);
            }
        }
        if String_::IsOneByteRepresentationUnderneath(string) {
            Self::SerializeString__u8_u16_0(this, string, &raw const no_gc)
        } else {
            Self::SerializeString__u16_u16_0(this, string, &raw const no_gc)
        }
    }

    pub unsafe fn SerializeString_1(this: *mut Self, mut object: Handle<String_>) -> bool {
        object = String_::Flatten_String__Handle((*this).isolate_, object, allocation_type::kYoung);
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let string = object.internal_op_deref_const_a21ff();
        if (*this).encoding_ == String_::ONE_BYTE_ENCODING {
            if String_::IsOneByteRepresentationUnderneath(string) {
                return Self::SerializeString__u8_u8_1(this, string, &raw const no_gc);
            } else {
                Self::ChangeEncoding(this);
            }
        }
        if String_::IsOneByteRepresentationUnderneath(string) {
            Self::SerializeString__u8_u16_1(this, string, &raw const no_gc)
        } else {
            Self::SerializeString__u16_u16_1(this, string, &raw const no_gc)
        }
    }

    #[inline(never)]
    pub unsafe fn Extend(this: *mut Self) {
        if (*this).part_length_ >= String_::kMaxLength as usize {
            // Set the flag and carry on. Delay throwing the exception till the end.
            (*this).current_index_ = 0;
            (*this).overflowed_ = true;
            return;
        }
        (*this).part_length_ = (*this).part_length_.wrapping_mul(Self::kPartLengthGrowthFactor);
        if (*this).encoding_ == String_::ONE_BYTE_ENCODING {
            let tmp_ptr = rt::operator_new(rt::array_size::<u8>((*this).part_length_, 0)) as *mut u8;
            rt::memcpy(tmp_ptr as *mut rt::c_void, (*this).one_byte_ptr_ as *const rt::c_void, (*this).current_index_);
            if (*this).one_byte_ptr_ != &raw mut (*this).one_byte_array_ as *mut u8 {
                if !(*this).one_byte_ptr_.is_null() {
                    rt::operator_delete((*this).one_byte_ptr_ as *mut rt::c_void);
                }
            }
            (*this).one_byte_ptr_ = tmp_ptr;
            (*this).part_ptr_ = (*this).one_byte_ptr_ as *mut rt::c_void;
        } else {
            let tmp_ptr = rt::operator_new(rt::array_size::<u16>((*this).part_length_, 0)) as *mut u16;
            let mut i: u32 = 0;
            while (i as usize) < (*this).current_index_ {
                *tmp_ptr.offset(i as isize) = *(*this).two_byte_ptr_.offset(i as isize);
                i = i.wrapping_add(1);
            }
            if !(*this).two_byte_ptr_.is_null() {
                rt::operator_delete((*this).two_byte_ptr_ as *mut rt::c_void);
            }
            (*this).two_byte_ptr_ = tmp_ptr;
            (*this).part_ptr_ = (*this).two_byte_ptr_ as *mut rt::c_void;
        }
    }

    #[inline(never)]
    pub unsafe fn ChangeEncoding(this: *mut Self) {
        (*this).encoding_ = String_::TWO_BYTE_ENCODING;
        (*this).two_byte_ptr_ = rt::operator_new(rt::array_size::<u16>((*this).part_length_, 0)) as *mut u16;
        let mut i: u32 = 0;
        while (i as usize) < (*this).current_index_ {
            *(*this).two_byte_ptr_.offset(i as isize) = *(*this).one_byte_ptr_.offset(i as isize) as u16;
            i = i.wrapping_add(1);
        }
        (*this).part_ptr_ = (*this).two_byte_ptr_ as *mut rt::c_void;
        if (*this).one_byte_ptr_ != &raw mut (*this).one_byte_array_ as *mut u8 {
            if !(*this).one_byte_ptr_.is_null() {
                rt::operator_delete((*this).one_byte_ptr_ as *mut rt::c_void);
            }
        }
        (*this).one_byte_ptr_ = std::ptr::null_mut::<u8>();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutBuffer<Char> {
    pub allocator_: *mut AccountingAllocator,
    pub stack_buffer_: [Char; kStackBufferSize],
    pub stack_buffer_size_: usize,
    pub cur_: *mut Char,
    pub segment_end_: *mut Char,
    pub zone_: __Cr_optional_695cf<Zone, __optional_move_base_Zone_0>,
    pub segments_: __Cr_optional_695cf<
        ZoneList<base_Vector_02473<Char>>,
        __Cr___optional_move_base_b371d<
            ZoneList<base_Vector_02473<Char>>,
            __Cr___optional_destruct_base_48189<ZoneList<base_Vector_02473<Char>>>,
        >,
    >,
}

impl<Char: Copy> OutBuffer<Char> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_695cf::<Zone, __optional_move_base_Zone_0>::__Cr_dtor_7b62e(&raw mut (*this).zone_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, allocator: *mut AccountingAllocator) {
        (*this).allocator_ = allocator;
        (*this).zone_ = __Cr_optional_695cf::<Zone, __optional_move_base_Zone_0>::__Cr_new_5e35f();
        (*this).segments_ = __Cr_optional_695cf::<
            ZoneList<base_Vector_02473<Char>>,
            __Cr___optional_move_base_b371d<
                ZoneList<base_Vector_02473<Char>>,
                __Cr___optional_destruct_base_48189<ZoneList<base_Vector_02473<Char>>>,
            >,
        >::__Cr_new_c98c5();
        (*this).cur_ = &raw mut (*this).stack_buffer_ as *mut Char;
        (*this).segment_end_ = (*this).cur_.add(kStackBufferSize);
    }

    #[inline]
    pub unsafe fn EnsureCapacity(this: *mut Self, size: usize) -> bool {
        if size <= Self::SegmentFreeChars(this) {
            return true;
        }
        if size > String_::kMaxLength as usize {
            return false;
        }
        Self::Extend(this, size);
        true
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize {
        if Self::ZoneUsed(this) {
            let mut length = (*this).stack_buffer_size_;
            for i in 0..ZoneList::<base_Vector_02473<Char>>::length(__Cr_optional_695cf::<
                ZoneList<base_Vector_02473<Char>>,
                __Cr___optional_move_base_b371d<
                    ZoneList<base_Vector_02473<Char>>,
                    __Cr___optional_destruct_base_48189<ZoneList<base_Vector_02473<Char>>>,
                >,
            >::__Cr_op_arrow_const_9997b(
                &raw const (*this).segments_
            ))
            .wrapping_sub(1)
            {
                length = length.wrapping_add(
                    (*ZoneList::<base_Vector_02473<Char>>::at(
                        __Cr_optional_695cf::<
                            ZoneList<base_Vector_02473<Char>>,
                            __Cr___optional_move_base_b371d<
                                ZoneList<base_Vector_02473<Char>>,
                                __Cr___optional_destruct_base_48189<ZoneList<base_Vector_02473<Char>>>,
                            >,
                        >::__Cr_op_arrow_const_9997b(&raw const (*this).segments_),
                        i,
                    ))
                    .size(),
                );
            }
            length = length.wrapping_add(Self::CurSegmentLength(this));
            length
        } else {
            Self::StackBufferLength(this)
        }
    }

    #[inline(never)]
    pub unsafe fn Extend(this: *mut Self, min_size: usize) {
        if Self::ZoneUsed(this) {
            base_Vector_02473::<Char>::Truncate(
                ZoneList::<base_Vector_02473<Char>>::last(__Cr_optional_695cf::<
                    ZoneList<base_Vector_02473<Char>>,
                    __Cr___optional_move_base_b371d<
                        ZoneList<base_Vector_02473<Char>>,
                        __Cr___optional_destruct_base_48189<ZoneList<base_Vector_02473<Char>>>,
                    >,
                >::__Cr_op_arrow_92809(
                    &raw mut (*this).segments_
                )),
                Self::CurSegmentLength(this),
            );
        } else {
            (*this).stack_buffer_size_ = Self::StackBufferLength(this);
            __Cr_optional_695cf::<Zone, __optional_move_base_Zone_0>::emplace_a297(
                &raw mut (*this).zone_,
                &raw mut (*this).allocator_,
                kJsonStringifierZoneName.p(),
            );
            __Cr_optional_695cf::<
                ZoneList<base_Vector_02473<Char>>,
                __Cr___optional_move_base_b371d<
                    ZoneList<base_Vector_02473<Char>>,
                    __Cr___optional_destruct_base_48189<ZoneList<base_Vector_02473<Char>>>,
                >,
            >::emplace_i32_ref(
                &raw mut (*this).segments_,
                &mut 1,
                &mut __Cr_optional_695cf::<Zone, __optional_move_base_Zone_0>::__Cr_value_cbd4b(&raw mut (*this).zone_),
            );
        }
        let new_segment_size = min_size.max(Self::SegmentCapacity(
            this,
            ZoneList::<base_Vector_02473<Char>>::length(__Cr_optional_695cf::<
                ZoneList<base_Vector_02473<Char>>,
                __Cr___optional_move_base_b371d<
                    ZoneList<base_Vector_02473<Char>>,
                    __Cr___optional_destruct_base_48189<ZoneList<base_Vector_02473<Char>>>,
                >,
            >::__Cr_op_arrow_92809(&raw mut (*this).segments_)) as usize,
        ));
        ZoneList::<base_Vector_02473<Char>>::internal_Add_T_Zone_ptr_a1ac3(
            __Cr_optional_695cf::<
                ZoneList<base_Vector_02473<Char>>,
                __Cr___optional_move_base_b371d<
                    ZoneList<base_Vector_02473<Char>>,
                    __Cr___optional_destruct_base_48189<ZoneList<base_Vector_02473<Char>>>,
                >,
            >::__Cr_op_arrow_92809(&raw mut (*this).segments_),
            &Zone::AllocateVector::<Char>(
                __Cr_optional_695cf::<Zone, __optional_move_base_Zone_0>::__Cr_op_arrow_f3827(&raw mut (*this).zone_),
                new_segment_size,
            ),
            __Cr_optional_695cf::<Zone, __optional_move_base_Zone_0>::__Cr_value_cbd4b(&raw mut (*this).zone_),
        );
        (*this).cur_ =
            (*ZoneList::<base_Vector_02473<Char>>::last(__Cr_optional_695cf::<
                ZoneList<base_Vector_02473<Char>>,
                __Cr___optional_move_base_b371d<
                    ZoneList<base_Vector_02473<Char>>,
                    __Cr___optional_destruct_base_48189<ZoneList<base_Vector_02473<Char>>>,
                >,
            >::__Cr_op_arrow_92809(&raw mut (*this).segments_)))
            .begin();
        (*this).segment_end_ =
            (*ZoneList::<base_Vector_02473<Char>>::last(__Cr_optional_695cf::<
                ZoneList<base_Vector_02473<Char>>,
                __Cr___optional_move_base_b371d<
                    ZoneList<base_Vector_02473<Char>>,
                    __Cr___optional_destruct_base_48189<ZoneList<base_Vector_02473<Char>>>,
                >,
            >::__Cr_op_arrow_92809(&raw mut (*this).segments_)))
            .end();
    }

    #[inline(always)]
    pub unsafe fn SegmentFreeChars(this: *const Self) -> usize {
        rt::ptr_diff((*this).segment_end_, (*this).cur_) as usize
    }

    #[inline(always)]
    pub unsafe fn StackBufferLength(this: *const Self) -> usize {
        rt::ptr_diff((*this).cur_, &raw const (*this).stack_buffer_ as *const Char) as usize
    }

    #[inline(always)]
    pub unsafe fn CurSegmentLength(this: *const Self) -> usize {
        rt::ptr_diff(
            (*this).cur_,
            (*ZoneList::<base_Vector_02473<Char>>::last(__Cr_optional_695cf::<
                ZoneList<base_Vector_02473<Char>>,
                __Cr___optional_move_base_b371d<
                    ZoneList<base_Vector_02473<Char>>,
                    __Cr___optional_destruct_base_48189<ZoneList<base_Vector_02473<Char>>>,
                >,
            >::__Cr_op_arrow_const_9997b(
                &raw const (*this).segments_
            )))
            .begin(),
        ) as usize
    }

    #[inline(always)]
    pub unsafe fn SegmentCapacity(this: *mut Self, segment: usize) -> usize {
        1u32.wrapping_shl(
            segment.wrapping_add(kInitialSegmentSizeHighestBit as usize).min(kMaxSegmentSizeHighestBit as usize) as u32,
        ) as usize
    }

    #[inline(always)]
    pub unsafe fn ZoneUsed(this: *const Self) -> bool {
        __optional_storage_base_Zone::__Cr_has_value_const_c7ad7(&raw const (*this).zone_.base.base.base.base.base)
    }
}

impl OutBuffer<u8> {
    #[inline(always)]
    pub unsafe fn internal_AppendCharacter_i8_i8_1854_1b2d5(this: *mut Self, c: i8) {
        let v_1 = (*this).cur_;
        (*this).cur_ = v_1.add(1);
        *v_1 = c as u8;
    }

    #[inline]
    pub unsafe fn internal_Append_u8_u8_ptr_usize_1861_d115b(this: *mut Self, chars: *const u8, length: usize) {
        CopyChars_u8_u8((*this).cur_, chars, length);
        (*this).cur_ = (*this).cur_.add(length);
    }

    #[inline]
    pub unsafe fn CopyTo_u8(this: *mut Self, mut dst: *mut u8) {
        if Self::ZoneUsed(this) {
            // Copy stack segment.
            CopyChars_u8_u8(dst, &raw mut (*this).stack_buffer_ as *const u8, (*this).stack_buffer_size_);
            dst = dst.add((*this).stack_buffer_size_);
            // Copy full segments.
            let mut i: i32 = 0;
            while i < ZoneList::<base_Vector_02473<u8>>::length(optional_ZoneList_Vector_u8::__Cr_op_arrow_92809(
                &raw mut (*this).segments_,
            ))
            .wrapping_sub(1)
            {
                let segment = *ZoneList::<base_Vector_02473<u8>>::op_index(
                    optional_ZoneList_Vector_u8::__Cr_value_7abb7(&raw mut (*this).segments_),
                    i,
                );
                let segment_length = segment.size();
                CopyChars_u8_u8(dst, segment.begin(), segment_length);
                dst = dst.add(segment_length);
                i = i.wrapping_add(1);
            }
            // Copy last (partially filled) segment.
            let segment = *ZoneList::<base_Vector_02473<u8>>::last(optional_ZoneList_Vector_u8::__Cr_op_arrow_92809(
                &raw mut (*this).segments_,
            ));
            CopyChars_u8_u8(dst, segment.begin(), Self::CurSegmentLength(this));
        } else {
            // Copy (partially filled) stack segment.
            CopyChars_u8_u8(dst, &raw mut (*this).stack_buffer_ as *const u8, Self::StackBufferLength(this));
        }
    }

    #[inline]
    pub unsafe fn internal_CopyTo_u16_u16_ptr_1891_61233(this: *mut Self, mut dst: *mut u16) {
        if Self::ZoneUsed(this) {
            // Copy stack segment.
            internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(
                dst,
                &raw mut (*this).stack_buffer_ as *const u8,
                (*this).stack_buffer_size_,
            );
            dst = dst.add((*this).stack_buffer_size_);
            // Copy full segments.
            let mut i: i32 = 0;
            while i < ZoneList::<base_Vector_02473<u8>>::length(optional_ZoneList_Vector_u8::__Cr_op_arrow_92809(
                &raw mut (*this).segments_,
            ))
            .wrapping_sub(1)
            {
                let segment = *ZoneList::<base_Vector_02473<u8>>::op_index(
                    optional_ZoneList_Vector_u8::__Cr_value_7abb7(&raw mut (*this).segments_),
                    i,
                );
                let segment_length = segment.size();
                internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(dst, segment.begin(), segment_length);
                dst = dst.add(segment_length);
                i = i.wrapping_add(1);
            }
            // Copy last (partially filled) segment.
            let segment = *ZoneList::<base_Vector_02473<u8>>::last(optional_ZoneList_Vector_u8::__Cr_op_arrow_92809(
                &raw mut (*this).segments_,
            ));
            internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(dst, segment.begin(), Self::CurSegmentLength(this));
        } else {
            // Copy (partially filled) stack segment.
            internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(
                dst,
                &raw mut (*this).stack_buffer_ as *const u8,
                Self::StackBufferLength(this),
            );
        }
    }
}

impl OutBuffer<u16> {
    #[inline(always)]
    pub unsafe fn internal_AppendCharacter_i8_i8_1854_bd076(this: *mut Self, c: i8) {
        let v_1 = (*this).cur_;
        (*this).cur_ = v_1.add(1);
        *v_1 = c as u16;
    }

    #[inline(always)]
    pub unsafe fn AppendCharacter_u16(this: *mut Self, c: u16) {
        let v_1 = (*this).cur_;
        (*this).cur_ = v_1.add(1);
        *v_1 = c;
    }

    #[inline]
    pub unsafe fn internal_Append_u8_u8_ptr_usize_1861_b745c(this: *mut Self, chars: *const u8, length: usize) {
        internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9((*this).cur_, chars, length);
        (*this).cur_ = (*this).cur_.add(length);
    }

    #[inline]
    pub unsafe fn Append_u16(this: *mut Self, chars: *const u16, length: usize) {
        CopyChars_u16_u16((*this).cur_, chars, length);
        (*this).cur_ = (*this).cur_.add(length);
    }

    #[inline]
    pub unsafe fn internal_CopyTo_u16_u16_ptr_1891_2d874(this: *mut Self, mut dst: *mut u16) {
        if Self::ZoneUsed(this) {
            // Copy stack segment.
            CopyChars_u16_u16(dst, &raw mut (*this).stack_buffer_ as *const u16, (*this).stack_buffer_size_);
            dst = dst.add((*this).stack_buffer_size_);
            // Copy full segments.
            let mut i: i32 = 0;
            while i < ZoneList::<base_Vector_02473<u16>>::length(optional_ZoneList_Vector_u16::__Cr_op_arrow_92809(
                &raw mut (*this).segments_,
            ))
            .wrapping_sub(1)
            {
                let segment = *ZoneList::<base_Vector_02473<u16>>::op_index(
                    optional_ZoneList_Vector_u16::__Cr_value_7abb7(&raw mut (*this).segments_),
                    i,
                );
                let segment_length = segment.size();
                CopyChars_u16_u16(dst, segment.begin(), segment_length);
                dst = dst.add(segment_length);
                i = i.wrapping_add(1);
            }
            // Copy last (partially filled) segment.
            let segment = *ZoneList::<base_Vector_02473<u16>>::last(optional_ZoneList_Vector_u16::__Cr_op_arrow_92809(
                &raw mut (*this).segments_,
            ));
            CopyChars_u16_u16(dst, segment.begin(), Self::CurSegmentLength(this));
        } else {
            // Copy (partially filled) stack segment.
            CopyChars_u16_u16(dst, &raw mut (*this).stack_buffer_ as *const u16, Self::StackBufferLength(this));
        }
    }
}

pub const kInitialSegmentSizeHighestBit: u8 = 11;

pub const kMaxSegmentSizeHighestBit: u8 = 15;

pub const kStackBufferSize: usize = 256;

pub type FastJsonStringifierResult = u32;
pub const SUCCESS: FastJsonStringifierResult = 0;
pub const JS_OBJECT: FastJsonStringifierResult = 1;
pub const JS_ARRAY: FastJsonStringifierResult = 2;
pub const UNDEFINED: FastJsonStringifierResult = 3;
pub const CHANGE_ENCODING: FastJsonStringifierResult = 4;
pub const SLOW_PATH: FastJsonStringifierResult = 5;
pub const EXCEPTION: FastJsonStringifierResult = 6;

pub type FastJsonStringifierObjectKeyResult = u8;
pub mod fast_json_stringifier_object_key_result {
    pub const kSuccess: u8 = 0;
    /// Two-byte key in one-byte stringifier.
    pub const kChangeEncoding: u8 = 1;
    /// Two-byte key (in two-byte stringifier) or requires escaping.
    pub const kSlowKey: u8 = 2;
    /// Extending the buffer failed.
    pub const kSlowPath: u8 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinuationRecord {
    pub type_: ContinuationRecord_Type,
    pub object_: internal_Tagged_351e1<Union_Smi_HeapNumber_64fc, Tagged_Object>,
    pub bytes: [u64; 2],
}

impl ContinuationRecord {
    #[inline(always)]
    pub unsafe fn js_array_(&self) -> *mut ContinuationRecord_Union_Struct_2186 {
        (&raw const *self as *mut u8).add(16) as *mut ContinuationRecord_Union_Struct_2186
    }

    #[inline(always)]
    pub unsafe fn js_object_(&self) -> *mut ContinuationRecord_Union_Struct_2190 {
        (&raw const *self as *mut u8).add(16) as *mut ContinuationRecord_Union_Struct_2190
    }

    #[inline(always)]
    pub unsafe fn object_key_(&self) -> *mut ContinuationRecord_Union_Struct_2197 {
        (&raw const *self as *mut u8).add(16) as *mut ContinuationRecord_Union_Struct_2197
    }
}

pub type ContinuationRecord_Type = u32;
impl ContinuationRecord {
    pub const kObject: ContinuationRecord_Type = 0;
    pub const kArray: ContinuationRecord_Type = 1;
    pub const kObjectResume_FastIterable: ContinuationRecord_Type = 2;
    pub const kObjectResume_SlowIterable: ContinuationRecord_Type = 3;
    pub const kObjectResume_Uninitialized: ContinuationRecord_Type = 4;
    pub const kArrayResume: ContinuationRecord_Type = 5;
    pub const kArrayResume_Holey: ContinuationRecord_Type = 6;
    pub const kArrayResume_WithInterrupts: ContinuationRecord_Type = 7;
    pub const kArrayResume_Holey_WithInterrupts: ContinuationRecord_Type = 8;
    /// Resume after encoding change.
    /// Object is any simple object that can be serialized
    /// successfully with TrySerializeSimpleObject().
    pub const kSimpleObject: ContinuationRecord_Type = 9;
    /// For encoding changes triggered by object keys.
    /// This is required (instead of simply resuming with the
    /// object/index that triggered the change), to avoid
    /// re-serializing '{' if the first property key triggered
    /// the change.
    pub const kObjectKey: ContinuationRecord_Type = 10;

    #[inline]
    pub unsafe fn ForSimpleObject(obj: internal_Tagged_351e1<JSAny, Tagged_Object>) -> Self {
        Self::new_u32(
            Self::kSimpleObject,
            internal_Tagged_351e1::<Union_Smi_HeapNumber_64fc, Tagged_Object>::internal_new_T_674_ebd87::<JSAny>(obj),
            0,
            0,
        )
    }

    #[inline]
    pub unsafe fn ForJSAny(
        obj: internal_Tagged_351e1<JSAny, Tagged_Object>,
        result: FastJsonStringifierResult,
    ) -> Self {
        Self::new_u32(
            Self::ContinuationTypeFromResult(result),
            internal_Tagged_351e1::<Union_Smi_HeapNumber_64fc, Tagged_Object>::internal_new_T_674_ebd87::<JSAny>(obj),
            0,
            0,
        )
    }

    #[inline]
    pub unsafe fn ForJSArray(obj: internal_Tagged_351e1<JSAny, Tagged_Object>) -> Self {
        Self::new_u32(
            Self::kArray,
            internal_Tagged_351e1::<Union_Smi_HeapNumber_64fc, Tagged_Object>::internal_new_T_674_ebd87::<JSAny>(obj),
            0,
            0,
        )
    }

    #[inline]
    pub unsafe fn ForJSArrayResume<const N: u32>(
        obj: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        index: u32,
        length: u32,
    ) -> Self {
        Self::new_u32(
            N,
            internal_Tagged_351e1::<Union_Smi_HeapNumber_64fc, Tagged_Object>::internal_new_T_674_97d97::<FixedArrayBase>(
                obj,
            ),
            index,
            length,
        )
    }

    #[inline]
    pub unsafe fn ForJSObjectResume<const FAST_ITERABLE_STATE: u8>(
        obj: internal_Tagged_351e1<JSAny, Tagged_Object>,
        descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: internal_Tagged_c3d49<DescriptorArray, Tagged_HeapObject>,
    ) -> Self {
        let mut type_: ContinuationRecord_Type = 0;
        match FAST_ITERABLE_STATE as DescriptorArray_FastIterableState {
            descriptor_array_fast_iterable_state::kJsonFast => {
                type_ = Self::kObjectResume_FastIterable;
            }
            descriptor_array_fast_iterable_state::kJsonSlow => {
                type_ = Self::kObjectResume_SlowIterable;
            }
            descriptor_array_fast_iterable_state::kUnknown => {
                type_ = Self::kObjectResume_Uninitialized;
            }
            _ => {}
        }
        Self::new_u16(
            type_,
            internal_Tagged_351e1::<Union_Smi_HeapNumber_64fc, Tagged_Object>::internal_new_T_674_ebd87::<JSAny>(obj),
            descriptor_idx,
            nof_descriptors,
            in_object_properties,
            in_object_properties_start,
            descriptors,
        )
    }

    #[inline]
    pub unsafe fn ForJSObject(obj: internal_Tagged_351e1<JSAny, Tagged_Object>) -> Self {
        Self::new_u16(
            Self::kObject,
            internal_Tagged_351e1::<Union_Smi_HeapNumber_64fc, Tagged_Object>::internal_new_T_674_ebd87::<JSAny>(obj),
            0,
            0,
            0,
            0,
            internal_Tagged_c3d49::<DescriptorArray, Tagged_HeapObject>::new(),
        )
    }

    #[inline]
    pub unsafe fn ForObjectKey(key: internal_Tagged_c3d49<String_, Tagged_HeapObject>, comma: bool) -> Self {
        Self::new(
            Self::kObjectKey,
            internal_Tagged_351e1::<Union_Smi_HeapNumber_64fc, Tagged_Object>::internal_new_T_674_97d97::<String_>(key),
            comma,
        )
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> ContinuationRecord_Type { (*this).type_ }

    #[inline]
    pub unsafe fn object(this: *const Self) -> internal_Tagged_351e1<Union_Smi_HeapNumber_64fc, Tagged_Object> {
        (*this).object_
    }

    #[inline]
    pub unsafe fn simple_object(this: *const Self) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
        internal_Cast_T_SourceLocation_520_9973d::<Union_Smi_HeapNumber_64fc, JSAny>(
            (*this).object_,
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn js_array(this: *const Self) -> internal_Tagged_c3d49<JSArray, Tagged_HeapObject> {
        internal_Cast_T_SourceLocation_520_7b03b::<Union_Smi_HeapNumber_64fc, JSArray>(
            (*this).object_,
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn array_elements(this: *const Self) -> internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject> {
        internal_Cast_T_SourceLocation_520_7b03b::<Union_Smi_HeapNumber_64fc, FixedArrayBase>(
            (*this).object_,
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn js_object(this: *const Self) -> internal_Tagged_c3d49<JSObject, Tagged_HeapObject> {
        internal_Cast_T_SourceLocation_520_7b03b::<Union_Smi_HeapNumber_64fc, JSObject>(
            (*this).object_,
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn object_key(this: *const Self) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        internal_Cast_T_SourceLocation_520_7b03b::<Union_Smi_HeapNumber_64fc, String_>(
            (*this).object_,
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn array_index(this: *const Self) -> u32 { (*(*this).js_array_()).index }

    #[inline]
    pub unsafe fn array_length(this: *const Self) -> u32 { (*(*this).js_array_()).length }

    #[inline]
    pub unsafe fn object_descriptor_idx(this: *const Self) -> u16 { (*(*this).js_object_()).descriptor_idx }

    #[inline]
    pub unsafe fn object_nof_descriptors(this: *const Self) -> u16 { (*(*this).js_object_()).nof_descriptors }

    #[inline]
    pub unsafe fn object_in_object_properties(this: *const Self) -> u8 { (*(*this).js_object_()).in_object_properties }

    #[inline]
    pub unsafe fn object_in_object_properties_start(this: *const Self) -> u8 {
        (*(*this).js_object_()).in_object_properties_start
    }

    #[inline]
    pub unsafe fn object_descriptors(this: *const Self) -> internal_Tagged_c3d49<DescriptorArray, Tagged_HeapObject> {
        (*(*this).js_object_()).descriptors
    }

    #[inline]
    pub unsafe fn object_key_comma(this: *const Self) -> bool { (*(*this).object_key_()).comma }

    #[inline]
    pub unsafe fn new_u32(
        type_: ContinuationRecord_Type,
        obj: internal_Tagged_351e1<Union_Smi_HeapNumber_64fc, Tagged_Object>,
        index: u32,
        length: u32,
    ) -> Self {
        let mut this = Self { type_, object_: obj, bytes: [0; 2] };
        *this.js_array_() = ContinuationRecord_Union_Struct_2186 { index, length };
        this
    }

    #[inline]
    pub unsafe fn new_u16(
        type_: ContinuationRecord_Type,
        obj: internal_Tagged_351e1<Union_Smi_HeapNumber_64fc, Tagged_Object>,
        descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: internal_Tagged_c3d49<DescriptorArray, Tagged_HeapObject>,
    ) -> Self {
        let mut this = Self { type_, object_: obj, bytes: [0; 2] };
        *this.js_object_() = ContinuationRecord_Union_Struct_2190 {
            descriptor_idx,
            nof_descriptors,
            in_object_properties,
            in_object_properties_start,
            descriptors,
        };
        this
    }

    #[inline]
    pub unsafe fn new(
        type_: ContinuationRecord_Type,
        obj: internal_Tagged_351e1<Union_Smi_HeapNumber_64fc, Tagged_Object>,
        comma: bool,
    ) -> Self {
        let mut this = Self { type_, object_: obj, bytes: [0; 2] };
        *this.object_key_() = ContinuationRecord_Union_Struct_2197 { comma };
        this
    }

    #[inline]
    pub unsafe fn ContinuationTypeFromResult(result: FastJsonStringifierResult) -> ContinuationRecord_Type {
        result.wrapping_sub(1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinuationRecord_Union_Struct_2186 {
    pub index: u32,
    pub length: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinuationRecord_Union_Struct_2190 {
    pub descriptor_idx: u16,
    pub nof_descriptors: u16,
    pub in_object_properties: u8,
    pub in_object_properties_start: u8,
    pub descriptors: internal_Tagged_c3d49<DescriptorArray, Tagged_HeapObject>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinuationRecord_Union_Struct_2197 {
    pub comma: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJsonStringifier<Char> {
    pub isolate_: *mut Isolate,
    pub buffer_: OutBuffer<Char>,
    pub stack_: SmallVector_ContinuationRecord_16,
    pub initial_jsobject_proto_: Tagged_HeapObject,
    pub initial_jsarray_proto_: Tagged_HeapObject,
}

impl rt::Destroy for FastJsonStringifier<u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FastJsonStringifier<u8>) { FastJsonStringifier::<u8>::dtor(this) }
}

impl<Char: Copy> FastJsonStringifier<Char> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SmallVector_ContinuationRecord_16::base_dtor_3888b(&raw mut (*this).stack_);
        OutBuffer::<Char>::dtor(&raw mut (*this).buffer_);
    }

    #[inline]
    pub unsafe fn ResultLength(this: *const Self) -> usize { OutBuffer::<Char>::length(&raw const (*this).buffer_) }

    #[inline(always)]
    pub unsafe fn EnsureCapacity(this: *mut Self, size: usize) -> bool {
        OutBuffer::<Char>::EnsureCapacity(&raw mut (*this).buffer_, size)
    }

    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        OutBuffer::<Char>::ctor(&raw mut (*this).buffer_, Isolate::allocator(isolate));
        SmallVector_ContinuationRecord_16::ctor::<{ base_kInlineSize_d7631 }>(&raw mut (*this).stack_);
        (*this).initial_jsobject_proto_ = Tagged_HeapObject::new();
        (*this).initial_jsarray_proto_ = Tagged_HeapObject::new();
    }

    #[inline(never)]
    pub unsafe fn HandleInterruptAndCheckCycle(this: *mut Self) -> FastJsonStringifierResult {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate_);
        // A TerminationException can actually trigger a GC when allocating the
        // message object. We don't touch any of the heap objects after we
        // encountered an exception, so this is fine.
        if StackLimitCheck::InterruptRequested(&raw mut interrupt_check, stack_guard_interrupt_level::kAnyEffect)
            && IsExceptionHole(StackGuard::HandleInterrupts(
                Isolate::stack_guard((*this).isolate_),
                stack_guard_interrupt_level::kNoGC,
            ))
        {
            return EXCEPTION;
        }
        if Self::CheckCycle(this) {
            // TODO(pthier): Construct exception message on fast-path and avoid falling
            // back to slow path just to handle the exception.
            return SLOW_PATH;
        }
        SUCCESS
    }

    #[inline(never)]
    pub unsafe fn CheckCycle(this: *mut Self) -> bool {
        let mut set = unordered_set_usize::new();
        let _set = rt::guard(&raw mut set);
        let mut i: u32 = 0;
        while (i as usize) < SmallVector_ContinuationRecord_16::size(&raw const (*this).stack_) {
            'next: {
                let rec = *SmallVector_ContinuationRecord_16::op_index(&raw mut (*this).stack_, i as usize);
                if ContinuationRecord::type_(&raw const rec) == ContinuationRecord::kObjectKey
                    || ContinuationRecord::type_(&raw const rec) == ContinuationRecord::kSimpleObject
                {
                    break 'next;
                }
                let obj = ContinuationRecord::object(&raw const rec).base;
                if __Cr_op_ne_T_T_abc4b::<usize, usize>(
                    unordered_set_usize::find_usize_ref(&raw mut set, &obj.base.ptr()),
                    unordered_set_usize::__Cr_end_58833(&raw mut set),
                ) {
                    return true;
                }
                unordered_set_usize::__Cr_insert_usize_ref_b7b15(&raw mut set, &mut obj.base.ptr());
            }
            i = i.wrapping_add(1);
        }
        false
    }
}

impl FastJsonStringifier<u8> {
    #[inline]
    pub unsafe fn CopyResultTo_u8(this: *mut Self, out_buffer: *mut u8) {
        OutBuffer::<u8>::CopyTo_u8(&raw mut (*this).buffer_, out_buffer);
    }

    #[inline]
    pub unsafe fn internal_CopyResultTo_u16_u16_ptr_2210_c2308(this: *mut Self, out_buffer: *mut u16) {
        OutBuffer::<u8>::internal_CopyTo_u16_u16_ptr_1891_61233(&raw mut (*this).buffer_, out_buffer);
    }

    #[inline(always)]
    pub unsafe fn internal_SeparatorUnchecked_bool_b1758(this: *mut Self, comma: bool) {
        if comma {
            Self::internal_AppendCharacterUnchecked_i8_i8_2274_b3b5e(this, b',' as i8);
        }
    }

    #[inline(always)]
    pub unsafe fn internal_Separator_bool_80c51(this: *mut Self, comma: bool) {
        if comma {
            Self::internal_AppendCharacter_i8_i8_2278_7df73(this, b',' as i8);
        }
    }

    #[inline(always)]
    pub unsafe fn internal_AppendCharacterUnchecked_i8_i8_2274_b3b5e(this: *mut Self, c: i8) {
        OutBuffer::<u8>::internal_AppendCharacter_i8_i8_1854_1b2d5(&raw mut (*this).buffer_, c);
    }

    #[inline(always)]
    pub unsafe fn internal_AppendCharacter_i8_i8_2278_7df73(this: *mut Self, c: i8) {
        Self::EnsureCapacity(this, 1);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_b3b5e(this, c);
    }

    #[inline(always)]
    pub unsafe fn internal_AppendCStringUnchecked_i8_ptr_usize_e1a38(this: *mut Self, chars: *const i8, len: usize) {
        OutBuffer::<u8>::internal_Append_u8_u8_ptr_usize_1861_d115b(&raw mut (*this).buffer_, chars as *const u8, len);
    }

    #[inline(always)]
    pub unsafe fn internal_AppendCStringUnchecked_i8_ptr_d64e1(this: *mut Self, chars: *const i8) {
        Self::internal_AppendCStringUnchecked_i8_ptr_usize_e1a38(this, chars, rt::strlen(chars));
    }

    #[inline(always)]
    pub unsafe fn internal_AppendCString_i8_ptr_usize_2ddc5(
        this: *mut Self,
        chars: *const i8,
        len: usize,
    ) -> FastJsonStringifierResult {
        if !Self::EnsureCapacity(this, len) {
            return SLOW_PATH;
        }
        Self::internal_AppendCStringUnchecked_i8_ptr_usize_e1a38(this, chars, len);
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn internal_AppendString_string_view_19737(
        this: *mut Self,
        str_: basic_string_view<i8, char_traits_i8>,
    ) -> FastJsonStringifierResult {
        Self::internal_AppendCString_i8_ptr_usize_2ddc5(this, str_.data(), str_.length())
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeSmi_Tagged_Smi_8f083(this: *mut Self, object: Tagged_Smi) {
        // sizeof(string) includes \0.
        rt::local!(chars, [i8; 11]);
        let buffer = base_Vector_02473::<i8>::new_T_usize(
            chars as *mut i8,
            FastJsonStringifier_SerializeSmi_kBufferSize as usize,
        );
        let str_ = IntToStringView(object.value(), buffer);
        Self::internal_AppendString_string_view_19737(this, str_);
    }

    pub unsafe fn internal_SerializeDouble_f64_6023a(this: *mut Self, number: f64) {
        if isinf_f64(number) || isnan_f64(number) {
            Self::internal_AppendCStringLiteral_i8_array_ref_2294_88361::<5>(this, c"null".as_ptr() as *const [i8; 5]);
            return;
        }
        rt::local!(chars, [i8; 100]);
        let buffer = base_Vector_02473::<i8>::new_T_usize(
            chars as *mut i8,
            FastJsonStringifier_SerializeDouble_kBufferSize as usize,
        );
        let str_ = DoubleToStringView(number, buffer);
        Self::internal_AppendString_string_view_19737(this, str_);
    }

    pub unsafe fn internal_SerializeObjectKey_0_Tagged_String__bool_DisallowGarbageCollection_r_c594d(
        this: *mut Self,
        key: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        comma: bool,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierObjectKeyResult {
        // This is slightly faster than the switch over instance types.
        let roots = ReadOnlyRoots::new_Isolate_ptr((*this).isolate_);
        let map = HeapObject::map(key.op_arrow() as *const HeapObject);
        if map.base.base.op_eq::<1>(roots.internalized_one_byte_string_map().base.base.base) {
            Self::internal_SerializeObjectKey_SeqOneByteString_0_Tagged_String__bool_DisallowGarbageCollection_r_c1d16(
                this, key, comma, no_gc,
            )
        } else if map.base.base.op_eq::<1>(roots.external_internalized_one_byte_string_map().base.base.base)
            || map.base.base.op_eq::<1>(roots.uncached_external_internalized_one_byte_string_map().base.base.base)
        {
            Self::internal_SerializeObjectKey_ExternalOneByteString_0_Tagged_String__bool_DisallowGarbageCollection_r_24840(this, key, comma, no_gc)
        } else {
            // no_escaping implies that all keys are one-byte.
            fast_json_stringifier_object_key_result::kChangeEncoding
        }
    }

    pub unsafe fn internal_SerializeObjectKey_1_Tagged_String__bool_DisallowGarbageCollection_r_9c26b(
        this: *mut Self,
        key: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        comma: bool,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierObjectKeyResult {
        // This is slightly faster than the switch over instance types.
        let roots = ReadOnlyRoots::new_Isolate_ptr((*this).isolate_);
        let map = HeapObject::map(key.op_arrow() as *const HeapObject);
        if map.base.base.op_eq::<1>(roots.internalized_one_byte_string_map().base.base.base) {
            Self::internal_SerializeObjectKey_SeqOneByteString_1_Tagged_String__bool_DisallowGarbageCollection_r_c0be3(
                this, key, comma, no_gc,
            )
        } else if map.base.base.op_eq::<1>(roots.external_internalized_one_byte_string_map().base.base.base)
            || map.base.base.op_eq::<1>(roots.uncached_external_internalized_one_byte_string_map().base.base.base)
        {
            Self::internal_SerializeObjectKey_ExternalOneByteString_1_Tagged_String__bool_DisallowGarbageCollection_r_8f6a0(this, key, comma, no_gc)
        } else {
            // no_escaping implies that all keys are one-byte.
            rt::fatal!(V8_Fatal, c"unreachable code")
        }
    }

    pub unsafe fn internal_SerializeObjectKey_ExternalOneByteString_0_Tagged_String__bool_DisallowGarbageCollection_r_24840(
        this: *mut Self,
        obj: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        comma: bool,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierObjectKeyResult {
        let string = internal_Cast_T_SourceLocation_520_d1ea1::<String_, ExternalOneByteString>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let chars = ExternalOneByteString::GetChars(string.op_arrow());
        let length = String_::length(string.op_arrow() as *const String_);
        let mut max_length = MaxEscapedStringLength(length as usize);
        max_length = max_length.wrapping_add(4);
        if !Self::EnsureCapacity(this, max_length) {
            return fast_json_stringifier_object_key_result::kSlowPath;
        }
        Self::internal_SeparatorUnchecked_bool_b1758(this, comma);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_b3b5e(this, b'"' as i8);
        let needs_escaping = Self::internal_AppendString_u8_u8_ptr_usize_DisallowGarbageCollection_ref_3407_712ce(
            this,
            chars,
            length as usize,
            no_gc,
        );
        let result: FastJsonStringifierObjectKeyResult = if size_of::<u8>() == 1 && !needs_escaping {
            fast_json_stringifier_object_key_result::kSuccess
        } else {
            fast_json_stringifier_object_key_result::kSlowKey
        };
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_b3b5e(this, b'"' as i8);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_b3b5e(this, b':' as i8);
        result
    }

    pub unsafe fn internal_SerializeObjectKey_ExternalOneByteString_1_Tagged_String__bool_DisallowGarbageCollection_r_8f6a0(
        this: *mut Self,
        obj: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        comma: bool,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierObjectKeyResult {
        let string = internal_Cast_T_SourceLocation_520_d1ea1::<String_, ExternalOneByteString>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let chars = ExternalOneByteString::GetChars(string.op_arrow());
        let length = String_::length(string.op_arrow() as *const String_);
        let mut max_length = length as usize;
        max_length = max_length.wrapping_add(4);
        if !Self::EnsureCapacity(this, max_length) {
            return fast_json_stringifier_object_key_result::kSlowPath;
        }
        Self::internal_SeparatorUnchecked_bool_b1758(this, comma);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_b3b5e(this, b'"' as i8);
        Self::internal_AppendStringNoEscapes_u8_u8_ptr_usize_DisallowGarbageCollection_ref_3419_eb16d(
            this,
            chars,
            length as usize,
            *no_gc,
        );
        let result = fast_json_stringifier_object_key_result::kSuccess;
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_b3b5e(this, b'"' as i8);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_b3b5e(this, b':' as i8);
        result
    }

    pub unsafe fn internal_SerializeObjectKey_SeqOneByteString_0_Tagged_String__bool_DisallowGarbageCollection_r_c1d16(
        this: *mut Self,
        obj: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        comma: bool,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierObjectKeyResult {
        let string = internal_Cast_T_SourceLocation_520_d1ea1::<String_, SeqOneByteString>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let chars: *const u8 = SeqOneByteString::GetChars(string.op_arrow(), *no_gc);
        let length = String_::length(string.op_arrow() as *const String_);
        let mut max_length = MaxEscapedStringLength(length as usize);
        max_length = max_length.wrapping_add(4);
        if !Self::EnsureCapacity(this, max_length) {
            return fast_json_stringifier_object_key_result::kSlowPath;
        }
        Self::internal_SeparatorUnchecked_bool_b1758(this, comma);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_b3b5e(this, b'"' as i8);
        let needs_escaping = Self::internal_AppendString_u8_u8_ptr_usize_DisallowGarbageCollection_ref_3407_712ce(
            this,
            chars,
            length as usize,
            no_gc,
        );
        let result: FastJsonStringifierObjectKeyResult = if size_of::<u8>() == 1 && !needs_escaping {
            fast_json_stringifier_object_key_result::kSuccess
        } else {
            fast_json_stringifier_object_key_result::kSlowKey
        };
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_b3b5e(this, b'"' as i8);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_b3b5e(this, b':' as i8);
        result
    }

    pub unsafe fn internal_SerializeObjectKey_SeqOneByteString_1_Tagged_String__bool_DisallowGarbageCollection_r_c0be3(
        this: *mut Self,
        obj: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        comma: bool,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierObjectKeyResult {
        let string = internal_Cast_T_SourceLocation_520_d1ea1::<String_, SeqOneByteString>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let chars: *const u8 = SeqOneByteString::GetChars(string.op_arrow(), *no_gc);
        let length = String_::length(string.op_arrow() as *const String_);
        let mut max_length = length as usize;
        max_length = max_length.wrapping_add(4);
        if !Self::EnsureCapacity(this, max_length) {
            return fast_json_stringifier_object_key_result::kSlowPath;
        }
        Self::internal_SeparatorUnchecked_bool_b1758(this, comma);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_b3b5e(this, b'"' as i8);
        Self::internal_AppendStringNoEscapes_u8_u8_ptr_usize_DisallowGarbageCollection_ref_3419_eb16d(
            this,
            chars,
            length as usize,
            *no_gc,
        );
        let result = fast_json_stringifier_object_key_result::kSuccess;
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_b3b5e(this, b'"' as i8);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_b3b5e(this, b':' as i8);
        result
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeString_ExternalOneByteString_Tagged_HeapObject_DisallowGarbageCollection_ref_ff46c(
        this: *mut Self,
        obj: Tagged_HeapObject,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierResult {
        let string = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ExternalOneByteString>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let chars = ExternalOneByteString::GetChars(string.op_arrow());
        let length = String_::length(string.op_arrow() as *const String_);
        // 2x double quote
        let max_length = MaxEscapedStringLength(length as usize).wrapping_add(2);
        if !Self::EnsureCapacity(this, max_length) {
            return SLOW_PATH;
        }
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_b3b5e(this, b'"' as i8);
        Self::internal_AppendString_u8_u8_ptr_usize_DisallowGarbageCollection_ref_3407_712ce(
            this,
            chars,
            length as usize,
            no_gc,
        );
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_b3b5e(this, b'"' as i8);
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeString_SeqOneByteString_Tagged_HeapObject_DisallowGarbageCollection_ref_cafc5(
        this: *mut Self,
        obj: Tagged_HeapObject,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierResult {
        let string = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SeqOneByteString>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let chars: *const u8 = SeqOneByteString::GetChars(string.op_arrow(), *no_gc);
        let length = String_::length(string.op_arrow() as *const String_);
        // 2x double quote
        let max_length = MaxEscapedStringLength(length as usize).wrapping_add(2);
        if !Self::EnsureCapacity(this, max_length) {
            return SLOW_PATH;
        }
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_b3b5e(this, b'"' as i8);
        Self::internal_AppendString_u8_u8_ptr_usize_DisallowGarbageCollection_ref_3407_712ce(
            this,
            chars,
            length as usize,
            no_gc,
        );
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_b3b5e(this, b'"' as i8);
        SUCCESS
    }

    pub unsafe fn internal_TrySerializeSimpleObject_Tagged_JSAny_b06c4(
        this: *mut Self,
        object: internal_Tagged_351e1<JSAny, Tagged_Object>,
    ) -> FastJsonStringifierResult {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        // GCMole doesn't handle kNoGC interrupts correctly.
        if IsSmi_Tagged_Object(object.base) {
            Self::internal_SerializeSmi_Tagged_Smi_8f083(
                this,
                internal_Cast_T_SourceLocation_520_16ead::<JSAny>(object, SourceLocation::CurrentIfDebug()),
            );
            return SUCCESS;
        }
        let obj = internal_Cast_T_SourceLocation_520_a53cd::<JSAny>(object, SourceLocation::CurrentIfDebug());
        let map = HeapObject::map(obj.op_arrow());
        let instance_type = Map::instance_type(map.op_arrow());
        match instance_type {
            instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE | instance_types::SEQ_ONE_BYTE_STRING_TYPE => Self::internal_SerializeString_SeqOneByteString_Tagged_HeapObject_DisallowGarbageCollection_ref_cafc5(this, obj, &raw const no_gc),
            instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE | instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE | instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE | instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => Self::internal_SerializeString_ExternalOneByteString_Tagged_HeapObject_DisallowGarbageCollection_ref_ff46c(this, obj, &raw const no_gc),
            instance_types::THIN_ONE_BYTE_STRING_TYPE => {
                let actual = internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<InternalizedString>(ThinString::actual(internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ThinString>(obj, SourceLocation::CurrentIfDebug()).op_arrow()));
                if IsExternalString_Tagged_HeapObject(actual.base) { Self::internal_SerializeString_ExternalOneByteString_Tagged_HeapObject_DisallowGarbageCollection_ref_ff46c(this, actual.base, &raw const no_gc) } else { Self::internal_SerializeString_SeqOneByteString_Tagged_HeapObject_DisallowGarbageCollection_ref_cafc5(this, actual.base, &raw const no_gc) }
            }
            instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE | instance_types::SEQ_TWO_BYTE_STRING_TYPE => Self::SerializeString(this, obj, no_gc),
            instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE | instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE | instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE | instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => Self::SerializeString(this, obj, no_gc),
            instance_types::THIN_TWO_BYTE_STRING_TYPE => CHANGE_ENCODING,
            instance_types::HEAP_NUMBER_TYPE => {
                Self::internal_SerializeDouble_f64_6023a(this, HeapNumber::value(internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<HeapNumber>(obj, SourceLocation::CurrentIfDebug()).op_arrow()));
                SUCCESS
            }
            instance_types::ODDBALL_TYPE => match Oddball::kind(internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Oddball>(obj, SourceLocation::CurrentIfDebug()).op_arrow()) {
                Oddball::kFalse => {
                    Self::internal_AppendCStringLiteral_i8_array_ref_2294_88361::<6>(this, c"false".as_ptr() as *const [i8; 6]);
                    SUCCESS
                }
                Oddball::kTrue => {
                    Self::internal_AppendCStringLiteral_i8_array_ref_2294_88361::<5>(this, c"true".as_ptr() as *const [i8; 5]);
                    SUCCESS
                }
                Oddball::kNull => {
                    Self::internal_AppendCStringLiteral_i8_array_ref_2294_88361::<5>(this, c"null".as_ptr() as *const [i8; 5]);
                    SUCCESS
                }
                _ => UNDEFINED,
            }
            instance_types::SYMBOL_TYPE => UNDEFINED,
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE => Self::internal_SerializeJSPrimitiveWrapper_Tagged_JSPrimitiveWrapper_DisallowGarbageCollec_48908(this, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSPrimitiveWrapper>(obj, SourceLocation::CurrentIfDebug()), &raw const no_gc),
            instance_types::JS_OBJECT_TYPE => JS_OBJECT,
            instance_types::JS_ARRAY_TYPE => JS_ARRAY,
            _ => SLOW_PATH,
        }
    }

    #[inline(never)]
    pub unsafe fn internal_SerializeJSPrimitiveWrapper_Tagged_JSPrimitiveWrapper_DisallowGarbageCollec_48908(
        this: *mut Self,
        obj: internal_Tagged_c3d49<JSPrimitiveWrapper, Tagged_HeapObject>,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierResult {
        // TODO(pthier): Consider extending IsStringWrapperToPrimitive to also cover
        // toString() and all JSPrimitiveWrappers to avoid some of the checks here.
        if MayHaveInterestingProperties(
            (*this).isolate_,
            internal_Tagged_c3d49::<JSReceiver, Tagged_HeapObject>::internal_new_T_768_2b277::<JSPrimitiveWrapper>(obj),
        ) {
            return SLOW_PATH;
        }
        let raw = JSPrimitiveWrapper::value(obj.op_arrow());
        if IsSymbol(raw.base) {
            // Symbol object wrapper is treated as a regular object.
            let map = HeapObject::map(obj.op_arrow() as *const HeapObject);
            // Check that object has no own properties.
            if !JSReceiver::HasFastProperties(obj.op_arrow() as *const JSReceiver) {
                return SLOW_PATH;
            }
            if Map::NumberOfOwnDescriptors(map.op_arrow()) != 0 {
                return SLOW_PATH;
            }
            // Check that object has no elements.
            let roots = ReadOnlyRoots::new_Isolate_ptr((*this).isolate_);
            let elements = JSObject::elements(obj.op_arrow() as *const JSObject);
            if elements.base.base.op_ne::<1>(roots.empty_fixed_array().base.base.base)
                && elements.base.base.op_ne::<1>(roots.empty_slow_element_dictionary().base.base.base)
            {
                return SLOW_PATH;
            }
            Self::internal_AppendCStringLiteral_i8_array_ref_2294_88361::<3>(this, c"{}".as_ptr() as *const [i8; 3]);
            return SUCCESS;
        } else if IsString(raw.base) {
            if !Protectors::IsStringWrapperToPrimitiveIntact((*this).isolate_) {
                return SLOW_PATH;
            }
            // We only fetch data properties in GetBuiltin, but GCMole doesn't know
            // that and assumes GCs can happen.
            // Check that toString() on the prototype chain is the expected builtin.
            if GetBuiltin(
                (*this).isolate_,
                internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::internal_new_T_768_2b277::<JSPrimitiveWrapper>(
                    obj,
                ),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_toString_string_ccdce(
                        Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                    ),
                ),
            ) != builtin::StringPrototypeToString
            {
                return SLOW_PATH;
            }
            let mut string =
                internal_Cast_T_SourceLocation_520_7b03b::<JSAny, String_>(raw, SourceLocation::CurrentIfDebug());
            loop {
                let result = String_::DispatchToSpecificType_e6ea(
                    string.op_arrow(),
                    &mut Overload_Lambda_Lambda_2a24::new(
                        FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2745::<u8> { no_gc, this_: this },
                        FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2748::<u8> { no_gc, this_: this },
                        FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2751::<u8> { no_gc, this_: this },
                        FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2754::<u8> { no_gc, this_: this },
                        FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2757::<u8> {
                            string: &raw mut string,
                            _of: std::marker::PhantomData,
                        },
                        FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2763::<u8> {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        },
                        FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2764::<u8> {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
                if result != UNDEFINED {
                    return result;
                }
            }
        } else if IsNumber(raw.base) {
            // We only fetch data properties in GetBuiltin, but GCMole doesn't know
            // that and assumes GCs can happen.
            // Check that valueOf() on the prototype chain is the expected builtin.
            if GetBuiltin(
                (*this).isolate_,
                internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::internal_new_T_768_2b277::<JSPrimitiveWrapper>(
                    obj,
                ),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_valueOf_string_2e04c(
                        Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                    ),
                ),
            ) != builtin::NumberPrototypeValueOf
            {
                return SLOW_PATH;
            }
            if IsSmi_Tagged_Object(raw.base) {
                Self::internal_SerializeSmi_Tagged_Smi_8f083(
                    this,
                    internal_Cast_T_SourceLocation_520_16ead::<JSAny>(raw, SourceLocation::CurrentIfDebug()),
                );
                return SUCCESS;
            }
            Self::internal_SerializeDouble_f64_6023a(
                this,
                HeapNumber::value(
                    internal_Cast_T_SourceLocation_520_7b03b::<JSAny, HeapNumber>(
                        raw,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ),
            );
            return SUCCESS;
        } else if IsBoolean(raw.base) {
            if IsTrue(raw.base) {
                Self::internal_AppendCStringLiteral_i8_array_ref_2294_88361::<5>(
                    this,
                    c"true".as_ptr() as *const [i8; 5],
                );
            } else {
                Self::internal_AppendCStringLiteral_i8_array_ref_2294_88361::<6>(
                    this,
                    c"false".as_ptr() as *const [i8; 6],
                );
            }
            return SUCCESS;
        } else if IsBigInt(raw.base) {
            return SLOW_PATH;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeJSObject_Tagged_JSObject_DisallowGarbageCollection_ref_6fdf7(
        this: *mut Self,
        obj: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierResult {
        let map = HeapObject::map(obj.op_arrow() as *const HeapObject);
        if !CanFastSerializeJSObjectFastPath(obj, (*this).initial_jsobject_proto_, map, (*this).isolate_) {
            return SLOW_PATH;
        }
        Self::internal_AppendCharacter_i8_i8_2278_7df73(this, b'{' as i8);
        let nof_descriptors = Map::NumberOfOwnDescriptors(map.op_arrow()) as u16;
        let in_object_properties = Map::GetInObjectProperties(map.op_arrow()) as u8;
        let in_object_properties_start = Map::GetInObjectPropertiesStartInWords(map.op_arrow());
        let descriptors = Map::instance_descriptors(map.op_arrow());
        let fast_iterable_state = DescriptorArray::fast_iterable(descriptors.op_arrow());
        match fast_iterable_state {
            descriptor_array_fast_iterable_state::kUnknown => {
                return Self::internal_ResumeJSObject_3_Tagged_JSObject_u16_u16_u8_u8_Tagged_Descriptor_96fbe(
                    this,
                    obj,
                    0,
                    nof_descriptors,
                    in_object_properties,
                    in_object_properties_start,
                    descriptors,
                    false,
                    no_gc,
                );
            }
            descriptor_array_fast_iterable_state::kJsonFast => {
                return Self::internal_ResumeJSObject_0_Tagged_JSObject_u16_u16_u8_u8_Tagged_Descriptor_3db8c(
                    this,
                    obj,
                    0,
                    nof_descriptors,
                    in_object_properties,
                    in_object_properties_start,
                    descriptors,
                    false,
                    no_gc,
                );
            }
            descriptor_array_fast_iterable_state::kJsonSlow => {
                return Self::internal_ResumeJSObject_1_Tagged_JSObject_u16_u16_u8_u8_Tagged_Descriptor_b69b4(
                    this,
                    obj,
                    0,
                    nof_descriptors,
                    in_object_properties,
                    in_object_properties_start,
                    descriptors,
                    false,
                    no_gc,
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn internal_ResumeJSObject_0_Tagged_JSObject_u16_u16_u8_u8_Tagged_Descriptor_3db8c(
        this: *mut Self,
        obj: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
        start_descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: internal_Tagged_c3d49<DescriptorArray, Tagged_HeapObject>,
        mut comma: bool,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierResult {
        let mut range = InternalIndex_Range::new_usize(start_descriptor_idx as usize, nof_descriptors as usize);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range);
        let end_1 = InternalIndex_Range::end(&raw mut range);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                // We don't deal with dictionary mode objects on the fast-path, so the index
                // is guaranteed to be less than uint16_t::max.
                let descriptor_idx = i.as_uint32() as u16;
                let name = DescriptorArray::GetKey(descriptors.op_arrow(), i);
                // Load the property using the descriptor index as the property index,
                // avoiding the need to read the property details.
                let mut property_index = descriptor_idx as i32;
                let is_inobject = property_index < in_object_properties as i32;
                let property: internal_Tagged_351e1<JSAny, Tagged_Object> = if is_inobject {
                    let offset =
                        (in_object_properties_start as i32).wrapping_add(property_index).wrapping_mul(kTaggedSize);
                    TaggedField_JSAny::internal_Relaxed_Load_Tagged_HeapObject_i32_a9f93(obj.base, offset)
                } else {
                    property_index = property_index.wrapping_sub(in_object_properties as i32);
                    internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<JSAny>(
                        PropertyArray::get(
                            JSReceiver::property_array(obj.op_arrow() as *const JSReceiver).op_arrow(),
                            property_index,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    )
                };
                let key_name =
                    internal_Cast_T_SourceLocation_520_d1ea1::<Name, String_>(name, SourceLocation::CurrentIfDebug());
                if IsUndefined(property.base) || IsSymbol(property.base) {
                    break 'next;
                }
                let key_result =
                    Self::internal_SerializeObjectKey_1_Tagged_String__bool_DisallowGarbageCollection_r_9c26b(
                        this, key_name, comma, no_gc,
                    );
                // TrySerializeSimpleObject won't trigger GCs. See DisableGCMole scopes in
                // SerializeJSPrimitiveWrapper for explanation.
                let result = Self::internal_TrySerializeSimpleObject_Tagged_JSAny_b06c4(this, property);
                match result {
                    SUCCESS => {
                        comma = true;
                    }
                    UNDEFINED => {}
                    JS_OBJECT | JS_ARRAY => {
                        SmallVector_ContinuationRecord_16::push_back(
                            &raw mut (*this).stack_,
                            ContinuationRecord::ForJSObjectResume::<0>(
                                internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_T_674_97d97::<JSObject>(
                                    obj,
                                ),
                                descriptor_idx.wrapping_add(1),
                                nof_descriptors,
                                in_object_properties,
                                in_object_properties_start,
                                descriptors,
                            ),
                        );
                        SmallVector_ContinuationRecord_16::push_back(
                            &raw mut (*this).stack_,
                            ContinuationRecord::ForJSAny(property, result),
                        );
                        return result;
                    }
                    CHANGE_ENCODING => {
                        SmallVector_ContinuationRecord_16::push_back(
                            &raw mut (*this).stack_,
                            ContinuationRecord::ForJSObjectResume::<0>(
                                internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_T_674_97d97::<JSObject>(
                                    obj,
                                ),
                                descriptor_idx.wrapping_add(1),
                                nof_descriptors,
                                in_object_properties,
                                in_object_properties_start,
                                descriptors,
                            ),
                        );
                        SmallVector_ContinuationRecord_16::push_back(
                            &raw mut (*this).stack_,
                            ContinuationRecord::ForSimpleObject(property),
                        );
                        return result;
                    }
                    SLOW_PATH | EXCEPTION => return result,
                    _ => {}
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::internal_AppendCharacter_i8_i8_2278_7df73(this, b'}' as i8);
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn internal_ResumeJSObject_1_Tagged_JSObject_u16_u16_u8_u8_Tagged_Descriptor_b69b4(
        this: *mut Self,
        obj: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
        start_descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: internal_Tagged_c3d49<DescriptorArray, Tagged_HeapObject>,
        mut comma: bool,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierResult {
        let mut range = InternalIndex_Range::new_usize(start_descriptor_idx as usize, nof_descriptors as usize);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range);
        let end_1 = InternalIndex_Range::end(&raw mut range);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                // We don't deal with dictionary mode objects on the fast-path, so the index
                // is guaranteed to be less than uint16_t::max.
                let descriptor_idx = i.as_uint32() as u16;
                let name = DescriptorArray::GetKey(descriptors.op_arrow(), i);
                if IsSymbol_Tagged_HeapObject(name.base) {
                    break 'next;
                }
                let details = DescriptorArray::GetDetails(descriptors.op_arrow(), i);
                if details.IsDontEnum() {
                    break 'next;
                }
                if details.location() != property_location::kField {
                    DescriptorArray::set_fast_iterable(
                        descriptors.op_arrow(),
                        descriptor_array_fast_iterable_state::kJsonSlow,
                    );
                    return SLOW_PATH;
                }
                // Load the property using the offset stored in the property details.
                let mut storage = obj.base;
                if !details.is_in_object() {
                    storage = JSReceiver::property_array(obj.op_arrow() as *const JSReceiver).base;
                }
                let offset = (details.field_offset() as i32).wrapping_mul(kTaggedSize);
                let property = TaggedField_JSAny::internal_Relaxed_Load_Tagged_HeapObject_i32_a9f93(storage, offset);
                let key_name =
                    internal_Cast_T_SourceLocation_520_d1ea1::<Name, String_>(name, SourceLocation::CurrentIfDebug());
                if IsUndefined(property.base) || IsSymbol(property.base) {
                    break 'next;
                }
                let key_result =
                    Self::internal_SerializeObjectKey_0_Tagged_String__bool_DisallowGarbageCollection_r_c594d(
                        this, key_name, comma, no_gc,
                    );
                if key_result != fast_json_stringifier_object_key_result::kSuccess {
                    DescriptorArray::set_fast_iterable(
                        descriptors.op_arrow(),
                        descriptor_array_fast_iterable_state::kJsonSlow,
                    );
                    if key_result == fast_json_stringifier_object_key_result::kSlowPath {
                        return SLOW_PATH;
                    }
                    if key_result == fast_json_stringifier_object_key_result::kChangeEncoding {
                        SmallVector_ContinuationRecord_16::base_emplace_back_T_219_b70d1(
                            &raw mut (*this).stack_,
                            &mut ContinuationRecord::ForJSObjectResume::<1>(
                                internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_T_674_97d97::<JSObject>(
                                    obj,
                                ),
                                descriptor_idx.wrapping_add(1),
                                nof_descriptors,
                                in_object_properties,
                                in_object_properties_start,
                                descriptors,
                            ),
                        );
                        if IsJSObjectExact(property.base) {
                            SmallVector_ContinuationRecord_16::base_emplace_back_T_219_b70d1(
                                &raw mut (*this).stack_,
                                &mut ContinuationRecord::ForJSObject(property),
                            );
                        } else if IsJSArray(property.base) {
                            SmallVector_ContinuationRecord_16::base_emplace_back_T_219_b70d1(
                                &raw mut (*this).stack_,
                                &mut ContinuationRecord::ForJSArray(property),
                            );
                        } else {
                            SmallVector_ContinuationRecord_16::base_emplace_back_T_219_b70d1(
                                &raw mut (*this).stack_,
                                &mut ContinuationRecord::ForSimpleObject(property),
                            );
                        }
                        SmallVector_ContinuationRecord_16::base_emplace_back_T_219_b70d1(
                            &raw mut (*this).stack_,
                            &mut ContinuationRecord::ForObjectKey(key_name, comma),
                        );
                        return CHANGE_ENCODING;
                    }
                }
                // TrySerializeSimpleObject won't trigger GCs. See DisableGCMole scopes in
                // SerializeJSPrimitiveWrapper for explanation.
                let result = Self::internal_TrySerializeSimpleObject_Tagged_JSAny_b06c4(this, property);
                match result {
                    SUCCESS => {
                        comma = true;
                    }
                    UNDEFINED => {}
                    JS_OBJECT | JS_ARRAY => {
                        SmallVector_ContinuationRecord_16::push_back(
                            &raw mut (*this).stack_,
                            ContinuationRecord::ForJSObjectResume::<1>(
                                internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_T_674_97d97::<JSObject>(
                                    obj,
                                ),
                                descriptor_idx.wrapping_add(1),
                                nof_descriptors,
                                in_object_properties,
                                in_object_properties_start,
                                descriptors,
                            ),
                        );
                        SmallVector_ContinuationRecord_16::push_back(
                            &raw mut (*this).stack_,
                            ContinuationRecord::ForJSAny(property, result),
                        );
                        return result;
                    }
                    CHANGE_ENCODING => {
                        SmallVector_ContinuationRecord_16::push_back(
                            &raw mut (*this).stack_,
                            ContinuationRecord::ForJSObjectResume::<1>(
                                internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_T_674_97d97::<JSObject>(
                                    obj,
                                ),
                                descriptor_idx.wrapping_add(1),
                                nof_descriptors,
                                in_object_properties,
                                in_object_properties_start,
                                descriptors,
                            ),
                        );
                        SmallVector_ContinuationRecord_16::push_back(
                            &raw mut (*this).stack_,
                            ContinuationRecord::ForSimpleObject(property),
                        );
                        return result;
                    }
                    SLOW_PATH | EXCEPTION => return result,
                    _ => {}
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::internal_AppendCharacter_i8_i8_2278_7df73(this, b'}' as i8);
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn internal_ResumeJSObject_3_Tagged_JSObject_u16_u16_u8_u8_Tagged_Descriptor_96fbe(
        this: *mut Self,
        obj: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
        start_descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: internal_Tagged_c3d49<DescriptorArray, Tagged_HeapObject>,
        mut comma: bool,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierResult {
        let mut range = InternalIndex_Range::new_usize(start_descriptor_idx as usize, nof_descriptors as usize);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range);
        let end_1 = InternalIndex_Range::end(&raw mut range);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                // We don't deal with dictionary mode objects on the fast-path, so the index
                // is guaranteed to be less than uint16_t::max.
                let descriptor_idx = i.as_uint32() as u16;
                let name = DescriptorArray::GetKey(descriptors.op_arrow(), i);
                if IsSymbol_Tagged_HeapObject(name.base) {
                    DescriptorArray::set_fast_iterable(
                        descriptors.op_arrow(),
                        descriptor_array_fast_iterable_state::kJsonSlow,
                    );
                    break 'next;
                }
                let details = DescriptorArray::GetDetails(descriptors.op_arrow(), i);
                if details.IsDontEnum() {
                    DescriptorArray::set_fast_iterable(
                        descriptors.op_arrow(),
                        descriptor_array_fast_iterable_state::kJsonSlow,
                    );
                    break 'next;
                }
                if details.location() != property_location::kField {
                    DescriptorArray::set_fast_iterable(
                        descriptors.op_arrow(),
                        descriptor_array_fast_iterable_state::kJsonSlow,
                    );
                    return SLOW_PATH;
                }
                // Load the property using the offset stored in the property details.
                let mut storage = obj.base;
                if !details.is_in_object() {
                    storage = JSReceiver::property_array(obj.op_arrow() as *const JSReceiver).base;
                }
                let offset = (details.field_offset() as i32).wrapping_mul(kTaggedSize);
                let property = TaggedField_JSAny::internal_Relaxed_Load_Tagged_HeapObject_i32_a9f93(storage, offset);
                let key_name =
                    internal_Cast_T_SourceLocation_520_d1ea1::<Name, String_>(name, SourceLocation::CurrentIfDebug());
                if IsUndefined(property.base) || IsSymbol(property.base) {
                    // Even if we don't serialize the key, check if it is fast iterable to
                    // avoid false positives in DescriptorArray::fast_iterable.
                    if !IsFastKey(key_name, no_gc) {
                        DescriptorArray::set_fast_iterable(
                            descriptors.op_arrow(),
                            descriptor_array_fast_iterable_state::kJsonSlow,
                        );
                    }
                    break 'next;
                }
                let key_result =
                    Self::internal_SerializeObjectKey_0_Tagged_String__bool_DisallowGarbageCollection_r_c594d(
                        this, key_name, comma, no_gc,
                    );
                if key_result != fast_json_stringifier_object_key_result::kSuccess {
                    DescriptorArray::set_fast_iterable(
                        descriptors.op_arrow(),
                        descriptor_array_fast_iterable_state::kJsonSlow,
                    );
                    if key_result == fast_json_stringifier_object_key_result::kSlowPath {
                        return SLOW_PATH;
                    }
                    if key_result == fast_json_stringifier_object_key_result::kChangeEncoding {
                        SmallVector_ContinuationRecord_16::base_emplace_back_T_219_b70d1(
                            &raw mut (*this).stack_,
                            &mut ContinuationRecord::ForJSObjectResume::<3>(
                                internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_T_674_97d97::<JSObject>(
                                    obj,
                                ),
                                descriptor_idx.wrapping_add(1),
                                nof_descriptors,
                                in_object_properties,
                                in_object_properties_start,
                                descriptors,
                            ),
                        );
                        if IsJSObjectExact(property.base) {
                            SmallVector_ContinuationRecord_16::base_emplace_back_T_219_b70d1(
                                &raw mut (*this).stack_,
                                &mut ContinuationRecord::ForJSObject(property),
                            );
                        } else if IsJSArray(property.base) {
                            SmallVector_ContinuationRecord_16::base_emplace_back_T_219_b70d1(
                                &raw mut (*this).stack_,
                                &mut ContinuationRecord::ForJSArray(property),
                            );
                        } else {
                            SmallVector_ContinuationRecord_16::base_emplace_back_T_219_b70d1(
                                &raw mut (*this).stack_,
                                &mut ContinuationRecord::ForSimpleObject(property),
                            );
                        }
                        SmallVector_ContinuationRecord_16::base_emplace_back_T_219_b70d1(
                            &raw mut (*this).stack_,
                            &mut ContinuationRecord::ForObjectKey(key_name, comma),
                        );
                        return CHANGE_ENCODING;
                    }
                }
                // TrySerializeSimpleObject won't trigger GCs. See DisableGCMole scopes in
                // SerializeJSPrimitiveWrapper for explanation.
                let result = Self::internal_TrySerializeSimpleObject_Tagged_JSAny_b06c4(this, property);
                match result {
                    SUCCESS => {
                        comma = true;
                    }
                    UNDEFINED => {}
                    JS_OBJECT | JS_ARRAY => {
                        SmallVector_ContinuationRecord_16::push_back(
                            &raw mut (*this).stack_,
                            ContinuationRecord::ForJSObjectResume::<3>(
                                internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_T_674_97d97::<JSObject>(
                                    obj,
                                ),
                                descriptor_idx.wrapping_add(1),
                                nof_descriptors,
                                in_object_properties,
                                in_object_properties_start,
                                descriptors,
                            ),
                        );
                        SmallVector_ContinuationRecord_16::push_back(
                            &raw mut (*this).stack_,
                            ContinuationRecord::ForJSAny(property, result),
                        );
                        return result;
                    }
                    CHANGE_ENCODING => {
                        SmallVector_ContinuationRecord_16::push_back(
                            &raw mut (*this).stack_,
                            ContinuationRecord::ForJSObjectResume::<3>(
                                internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_T_674_97d97::<JSObject>(
                                    obj,
                                ),
                                descriptor_idx.wrapping_add(1),
                                nof_descriptors,
                                in_object_properties,
                                in_object_properties_start,
                                descriptors,
                            ),
                        );
                        SmallVector_ContinuationRecord_16::push_back(
                            &raw mut (*this).stack_,
                            ContinuationRecord::ForSimpleObject(property),
                        );
                        return result;
                    }
                    SLOW_PATH | EXCEPTION => return result,
                    _ => {}
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::internal_AppendCharacter_i8_i8_2278_7df73(this, b'}' as i8);
        if nof_descriptors as i32 == DescriptorArray::number_of_descriptors(descriptors.op_arrow()) as i32 {
            DescriptorArray::set_fast_iterable_if(
                descriptors.op_arrow(),
                descriptor_array_fast_iterable_state::kJsonFast,
                descriptor_array_fast_iterable_state::kUnknown,
            );
        }
        SUCCESS
    }

    pub unsafe fn internal_SerializeJSArray_Tagged_JSArray_da665(
        this: *mut Self,
        array: internal_Tagged_c3d49<JSArray, Tagged_HeapObject>,
    ) -> FastJsonStringifierResult {
        if !CanFastSerializeJSArrayFastPath(array, (*this).initial_jsarray_proto_, (*this).isolate_) {
            return SLOW_PATH;
        }
        Self::internal_AppendCharacter_i8_i8_2278_7df73(this, b'[' as i8);
        let length: u32 = rt::f64_to_u32(Object::NumberValue_Tagged_Number(JSArray::length(array.op_arrow())));
        let elements = JSObject::elements(array.op_arrow() as *const JSObject);
        match JSObject::GetElementsKind(array.op_arrow() as *const JSObject) {
            PACKED_SMI_ELEMENTS => {
                if length > kArrayInterruptLength {
                    Self::internal_SerializeFixedArrayWithInterruptCheck_0_Tagged_FixedArrayBase_u32_u32_3039_dab88(
                        this, elements, 0, length,
                    )
                } else {
                    Self::internal_SerializeFixedArray_0_Tagged_FixedArrayBase_u32_u32_3083_5b84e(
                        this, elements, 0, length,
                    )
                }
            }
            PACKED_ELEMENTS => {
                if length > kArrayInterruptLength {
                    Self::internal_SerializeFixedArrayWithInterruptCheck_2_Tagged_FixedArrayBase_u32_u32_3039_1bafc(
                        this, elements, 0, length,
                    )
                } else {
                    Self::internal_SerializeFixedArray_2_Tagged_FixedArrayBase_u32_u32_3083_c5745(
                        this, elements, 0, length,
                    )
                }
            }
            PACKED_DOUBLE_ELEMENTS => {
                if length > kArrayInterruptLength {
                    Self::internal_SerializeFixedArrayWithInterruptCheck_4_Tagged_FixedArrayBase_u32_u32_3039_f998b(
                        this, elements, 0, length,
                    )
                } else {
                    Self::internal_SerializeFixedArray_4_Tagged_FixedArrayBase_u32_u32_3083_74bf9(
                        this, elements, 0, length,
                    )
                }
            }
            HOLEY_SMI_ELEMENTS => {
                if !Protectors::IsNoElementsIntact((*this).isolate_) {
                    return SLOW_PATH;
                }
                if length > kArrayInterruptLength {
                    Self::internal_SerializeFixedArrayWithInterruptCheck_1_Tagged_FixedArrayBase_u32_u32_3039_f4d77(
                        this, elements, 0, length,
                    )
                } else {
                    Self::internal_SerializeFixedArray_1_Tagged_FixedArrayBase_u32_u32_3083_10f0b(
                        this, elements, 0, length,
                    )
                }
            }
            HOLEY_ELEMENTS => {
                if !Protectors::IsNoElementsIntact((*this).isolate_) {
                    return SLOW_PATH;
                }
                if length > kArrayInterruptLength {
                    Self::internal_SerializeFixedArrayWithInterruptCheck_3_Tagged_FixedArrayBase_u32_u32_3039_c2639(
                        this, elements, 0, length,
                    )
                } else {
                    Self::internal_SerializeFixedArray_3_Tagged_FixedArrayBase_u32_u32_3083_a452b(
                        this, elements, 0, length,
                    )
                }
            }
            HOLEY_DOUBLE_ELEMENTS => {
                if !Protectors::IsNoElementsIntact((*this).isolate_) {
                    return SLOW_PATH;
                }
                if length > kArrayInterruptLength {
                    Self::internal_SerializeFixedArrayWithInterruptCheck_5_Tagged_FixedArrayBase_u32_u32_3039_01128(
                        this, elements, 0, length,
                    )
                } else {
                    Self::internal_SerializeFixedArray_5_Tagged_FixedArrayBase_u32_u32_3083_9a805(
                        this, elements, 0, length,
                    )
                }
            }
            _ => SLOW_PATH,
        }
    }

    pub unsafe fn internal_SerializeFixedArrayWithInterruptCheck_5_Tagged_FixedArrayBase_u32_u32_3039_01128(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        start_index: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate_);
        let mut limit = length.min(start_index.wrapping_add(kArrayInterruptLength));
        // GCMole doesn't handle kNoGC interrupts correctly.
        let mut i = start_index;
        loop {
            while i < limit {
                let result = Self::internal_SerializeFixedArrayElement_Tagged_FixedDoubleArray_u32_u32_3099_03c57(
                    this,
                    internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedDoubleArray>(
                        elements,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    i,
                    length,
                );
                if result != SUCCESS {
                    return result;
                }
                i = i.wrapping_add(1);
            }
            if i >= length {
                Self::internal_AppendCharacter_i8_i8_2278_7df73(this, b']' as i8);
                return SUCCESS;
            }
            limit = length.min(limit.wrapping_add(kArrayInterruptLength));
            // A TerminationException can actually trigger a GC when allocating the
            // message object. We don't touch any of the heap objects after we
            // encountered an exception, so this is fine.
            if StackLimitCheck::InterruptRequested(&raw mut interrupt_check, stack_guard_interrupt_level::kAnyEffect)
                && IsExceptionHole(StackGuard::HandleInterrupts(
                    Isolate::stack_guard((*this).isolate_),
                    stack_guard_interrupt_level::kNoGC,
                ))
            {
                return EXCEPTION;
            }
        }
    }

    pub unsafe fn internal_SerializeFixedArrayWithInterruptCheck_3_Tagged_FixedArrayBase_u32_u32_3039_c2639(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        start_index: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate_);
        let mut limit = length.min(start_index.wrapping_add(kArrayInterruptLength));
        // GCMole doesn't handle kNoGC interrupts correctly.
        let mut i = start_index;
        loop {
            while i < limit {
                let result =
                    Self::internal_SerializeFixedArrayElement_3_1_FixedArray_Tagged_FixedArray_u32_u32_3099_9c0cd(
                        this,
                        internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                            elements,
                            SourceLocation::CurrentIfDebug(),
                        ),
                        i,
                        length,
                    );
                if result != SUCCESS {
                    return result;
                }
                i = i.wrapping_add(1);
            }
            if i >= length {
                Self::internal_AppendCharacter_i8_i8_2278_7df73(this, b']' as i8);
                return SUCCESS;
            }
            limit = length.min(limit.wrapping_add(kArrayInterruptLength));
            // A TerminationException can actually trigger a GC when allocating the
            // message object. We don't touch any of the heap objects after we
            // encountered an exception, so this is fine.
            if StackLimitCheck::InterruptRequested(&raw mut interrupt_check, stack_guard_interrupt_level::kAnyEffect)
                && IsExceptionHole(StackGuard::HandleInterrupts(
                    Isolate::stack_guard((*this).isolate_),
                    stack_guard_interrupt_level::kNoGC,
                ))
            {
                return EXCEPTION;
            }
        }
    }

    pub unsafe fn internal_SerializeFixedArrayWithInterruptCheck_1_Tagged_FixedArrayBase_u32_u32_3039_f4d77(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        start_index: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate_);
        let mut limit = length.min(start_index.wrapping_add(kArrayInterruptLength));
        // GCMole doesn't handle kNoGC interrupts correctly.
        let mut i = start_index;
        loop {
            while i < limit {
                let result = Self::internal_SerializeFixedArrayElement_Tagged_FixedArray_u32_u32_3099_0542d(
                    this,
                    internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                        elements,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    i,
                    length,
                );
                if result != SUCCESS {
                    return result;
                }
                i = i.wrapping_add(1);
            }
            if i >= length {
                Self::internal_AppendCharacter_i8_i8_2278_7df73(this, b']' as i8);
                return SUCCESS;
            }
            limit = length.min(limit.wrapping_add(kArrayInterruptLength));
            // A TerminationException can actually trigger a GC when allocating the
            // message object. We don't touch any of the heap objects after we
            // encountered an exception, so this is fine.
            if StackLimitCheck::InterruptRequested(&raw mut interrupt_check, stack_guard_interrupt_level::kAnyEffect)
                && IsExceptionHole(StackGuard::HandleInterrupts(
                    Isolate::stack_guard((*this).isolate_),
                    stack_guard_interrupt_level::kNoGC,
                ))
            {
                return EXCEPTION;
            }
        }
    }

    pub unsafe fn internal_SerializeFixedArrayWithInterruptCheck_4_Tagged_FixedArrayBase_u32_u32_3039_f998b(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        start_index: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate_);
        let mut limit = length.min(start_index.wrapping_add(kArrayInterruptLength));
        // GCMole doesn't handle kNoGC interrupts correctly.
        let mut i = start_index;
        loop {
            while i < limit {
                let result = Self::internal_SerializeFixedArrayElement_Tagged_FixedDoubleArray_u32_u32_3099_f6345(
                    this,
                    internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedDoubleArray>(
                        elements,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    i,
                    length,
                );
                if result != SUCCESS {
                    return result;
                }
                i = i.wrapping_add(1);
            }
            if i >= length {
                Self::internal_AppendCharacter_i8_i8_2278_7df73(this, b']' as i8);
                return SUCCESS;
            }
            limit = length.min(limit.wrapping_add(kArrayInterruptLength));
            // A TerminationException can actually trigger a GC when allocating the
            // message object. We don't touch any of the heap objects after we
            // encountered an exception, so this is fine.
            if StackLimitCheck::InterruptRequested(&raw mut interrupt_check, stack_guard_interrupt_level::kAnyEffect)
                && IsExceptionHole(StackGuard::HandleInterrupts(
                    Isolate::stack_guard((*this).isolate_),
                    stack_guard_interrupt_level::kNoGC,
                ))
            {
                return EXCEPTION;
            }
        }
    }

    pub unsafe fn internal_SerializeFixedArrayWithInterruptCheck_2_Tagged_FixedArrayBase_u32_u32_3039_1bafc(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        start_index: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate_);
        let mut limit = length.min(start_index.wrapping_add(kArrayInterruptLength));
        // GCMole doesn't handle kNoGC interrupts correctly.
        let mut i = start_index;
        loop {
            while i < limit {
                let result =
                    Self::internal_SerializeFixedArrayElement_2_1_FixedArray_Tagged_FixedArray_u32_u32_3099_24d36(
                        this,
                        internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                            elements,
                            SourceLocation::CurrentIfDebug(),
                        ),
                        i,
                        length,
                    );
                if result != SUCCESS {
                    return result;
                }
                i = i.wrapping_add(1);
            }
            if i >= length {
                Self::internal_AppendCharacter_i8_i8_2278_7df73(this, b']' as i8);
                return SUCCESS;
            }
            limit = length.min(limit.wrapping_add(kArrayInterruptLength));
            // A TerminationException can actually trigger a GC when allocating the
            // message object. We don't touch any of the heap objects after we
            // encountered an exception, so this is fine.
            if StackLimitCheck::InterruptRequested(&raw mut interrupt_check, stack_guard_interrupt_level::kAnyEffect)
                && IsExceptionHole(StackGuard::HandleInterrupts(
                    Isolate::stack_guard((*this).isolate_),
                    stack_guard_interrupt_level::kNoGC,
                ))
            {
                return EXCEPTION;
            }
        }
    }

    pub unsafe fn internal_SerializeFixedArrayWithInterruptCheck_0_Tagged_FixedArrayBase_u32_u32_3039_dab88(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        start_index: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate_);
        let mut limit = length.min(start_index.wrapping_add(kArrayInterruptLength));
        // GCMole doesn't handle kNoGC interrupts correctly.
        let mut i = start_index;
        loop {
            while i < limit {
                let result = Self::internal_SerializeFixedArrayElement_Tagged_FixedArray_u32_u32_3099_96d85(
                    this,
                    internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                        elements,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    i,
                    length,
                );
                if result != SUCCESS {
                    return result;
                }
                i = i.wrapping_add(1);
            }
            if i >= length {
                Self::internal_AppendCharacter_i8_i8_2278_7df73(this, b']' as i8);
                return SUCCESS;
            }
            limit = length.min(limit.wrapping_add(kArrayInterruptLength));
            // A TerminationException can actually trigger a GC when allocating the
            // message object. We don't touch any of the heap objects after we
            // encountered an exception, so this is fine.
            if StackLimitCheck::InterruptRequested(&raw mut interrupt_check, stack_guard_interrupt_level::kAnyEffect)
                && IsExceptionHole(StackGuard::HandleInterrupts(
                    Isolate::stack_guard((*this).isolate_),
                    stack_guard_interrupt_level::kNoGC,
                ))
            {
                return EXCEPTION;
            }
        }
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArray_5_Tagged_FixedArrayBase_u32_u32_3083_9a805(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        start_index: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        for i in start_index..length {
            let result = Self::internal_SerializeFixedArrayElement_Tagged_FixedDoubleArray_u32_u32_3099_03c57(
                this,
                internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedDoubleArray>(
                    elements,
                    SourceLocation::CurrentIfDebug(),
                ),
                i,
                length,
            );
            if result != SUCCESS {
                return result;
            }
        }
        Self::internal_AppendCharacter_i8_i8_2278_7df73(this, b']' as i8);
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArray_3_Tagged_FixedArrayBase_u32_u32_3083_a452b(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        start_index: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        for i in start_index..length {
            let result = Self::internal_SerializeFixedArrayElement_3_0_FixedArray_Tagged_FixedArray_u32_u32_3099_d543e(
                this,
                internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                    elements,
                    SourceLocation::CurrentIfDebug(),
                ),
                i,
                length,
            );
            if result != SUCCESS {
                return result;
            }
        }
        Self::internal_AppendCharacter_i8_i8_2278_7df73(this, b']' as i8);
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArray_1_Tagged_FixedArrayBase_u32_u32_3083_10f0b(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        start_index: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        for i in start_index..length {
            let result = Self::internal_SerializeFixedArrayElement_Tagged_FixedArray_u32_u32_3099_0542d(
                this,
                internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                    elements,
                    SourceLocation::CurrentIfDebug(),
                ),
                i,
                length,
            );
            if result != SUCCESS {
                return result;
            }
        }
        Self::internal_AppendCharacter_i8_i8_2278_7df73(this, b']' as i8);
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArray_4_Tagged_FixedArrayBase_u32_u32_3083_74bf9(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        start_index: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        for i in start_index..length {
            let result = Self::internal_SerializeFixedArrayElement_Tagged_FixedDoubleArray_u32_u32_3099_f6345(
                this,
                internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedDoubleArray>(
                    elements,
                    SourceLocation::CurrentIfDebug(),
                ),
                i,
                length,
            );
            if result != SUCCESS {
                return result;
            }
        }
        Self::internal_AppendCharacter_i8_i8_2278_7df73(this, b']' as i8);
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArray_2_Tagged_FixedArrayBase_u32_u32_3083_c5745(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        start_index: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        for i in start_index..length {
            let result = Self::internal_SerializeFixedArrayElement_2_0_FixedArray_Tagged_FixedArray_u32_u32_3099_2c28f(
                this,
                internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                    elements,
                    SourceLocation::CurrentIfDebug(),
                ),
                i,
                length,
            );
            if result != SUCCESS {
                return result;
            }
        }
        Self::internal_AppendCharacter_i8_i8_2278_7df73(this, b']' as i8);
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArray_0_Tagged_FixedArrayBase_u32_u32_3083_5b84e(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        start_index: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        for i in start_index..length {
            let result = Self::internal_SerializeFixedArrayElement_Tagged_FixedArray_u32_u32_3099_96d85(
                this,
                internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                    elements,
                    SourceLocation::CurrentIfDebug(),
                ),
                i,
                length,
            );
            if result != SUCCESS {
                return result;
            }
        }
        Self::internal_AppendCharacter_i8_i8_2278_7df73(this, b']' as i8);
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArrayElement_3_0_FixedArray_Tagged_FixedArray_u32_u32_3099_d543e(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        if FixedArray::is_the_hole(elements.op_arrow(), (*this).isolate_, i) {
            // "null" + optional comma
            if !Self::EnsureCapacity(this, 5) {
                return SLOW_PATH;
            }
            Self::internal_SeparatorUnchecked_bool_b1758(this, i > 0);
            Self::internal_AppendCStringLiteralUnchecked_i8_array_ref_2285_96771::<5>(
                this,
                c"null".as_ptr() as *const [i8; 5],
            );
            return SUCCESS;
        }
        Self::internal_Separator_bool_80c51(this, i > 0);
        let obj = internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<JSAny>(
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                elements.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        // TrySerializeSimpleObject won't trigger GCs. See DisableGCMole scopes in
        // SerializeJSPrimitiveWrapper for explanation.
        let result = Self::internal_TrySerializeSimpleObject_Tagged_JSAny_b06c4(this, obj);
        match result {
            UNDEFINED => {
                Self::internal_AppendCStringLiteral_i8_array_ref_2294_88361::<5>(
                    this,
                    c"null".as_ptr() as *const [i8; 5],
                );
                return SUCCESS;
            }
            CHANGE_ENCODING => {
                SmallVector_ContinuationRecord_16::push_back(
                    &raw mut (*this).stack_,
                    ContinuationRecord::ForJSArrayResume::<{ ContinuationRecord::kArrayResume_Holey }>(
                        internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_2b277::<
                            FixedArray,
                        >(elements),
                        i.wrapping_add(1),
                        length,
                    ),
                );
                SmallVector_ContinuationRecord_16::push_back(
                    &raw mut (*this).stack_,
                    ContinuationRecord::ForSimpleObject(obj),
                );
                return result;
            }
            JS_OBJECT | JS_ARRAY => {
                SmallVector_ContinuationRecord_16::push_back(
                    &raw mut (*this).stack_,
                    ContinuationRecord::ForJSArrayResume::<{ ContinuationRecord::kArrayResume_Holey }>(
                        internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_2b277::<
                            FixedArray,
                        >(elements),
                        i.wrapping_add(1),
                        length,
                    ),
                );
                if result == JS_OBJECT {
                    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
                    let obj_result =
                        Self::internal_SerializeJSObject_Tagged_JSObject_DisallowGarbageCollection_ref_6fdf7(
                            this,
                            internal_Cast_T_SourceLocation_520_7b03b::<JSAny, JSObject>(
                                obj,
                                SourceLocation::CurrentIfDebug(),
                            ),
                            &raw const no_gc,
                        );
                    if obj_result == SUCCESS {
                        SmallVector_ContinuationRecord_16::base_pop_back_usize_7af63(&raw mut (*this).stack_, 1);
                    }
                    return obj_result;
                }
                SmallVector_ContinuationRecord_16::push_back(
                    &raw mut (*this).stack_,
                    ContinuationRecord::ForJSAny(obj, result),
                );
                return result;
            }
            SUCCESS | SLOW_PATH | EXCEPTION => return result,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArrayElement_3_1_FixedArray_Tagged_FixedArray_u32_u32_3099_9c0cd(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        if FixedArray::is_the_hole(elements.op_arrow(), (*this).isolate_, i) {
            // "null" + optional comma
            if !Self::EnsureCapacity(this, 5) {
                return SLOW_PATH;
            }
            Self::internal_SeparatorUnchecked_bool_b1758(this, i > 0);
            Self::internal_AppendCStringLiteralUnchecked_i8_array_ref_2285_96771::<5>(
                this,
                c"null".as_ptr() as *const [i8; 5],
            );
            return SUCCESS;
        }
        Self::internal_Separator_bool_80c51(this, i > 0);
        let obj = internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<JSAny>(
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                elements.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        // TrySerializeSimpleObject won't trigger GCs. See DisableGCMole scopes in
        // SerializeJSPrimitiveWrapper for explanation.
        let result = Self::internal_TrySerializeSimpleObject_Tagged_JSAny_b06c4(this, obj);
        match result {
            UNDEFINED => {
                Self::internal_AppendCStringLiteral_i8_array_ref_2294_88361::<5>(
                    this,
                    c"null".as_ptr() as *const [i8; 5],
                );
                return SUCCESS;
            }
            CHANGE_ENCODING => {
                SmallVector_ContinuationRecord_16::push_back(
                    &raw mut (*this).stack_,
                    ContinuationRecord::ForJSArrayResume::<{ ContinuationRecord::kArrayResume_Holey_WithInterrupts }>(
                        internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_2b277::<
                            FixedArray,
                        >(elements),
                        i.wrapping_add(1),
                        length,
                    ),
                );
                SmallVector_ContinuationRecord_16::push_back(
                    &raw mut (*this).stack_,
                    ContinuationRecord::ForSimpleObject(obj),
                );
                return result;
            }
            JS_OBJECT | JS_ARRAY => {
                SmallVector_ContinuationRecord_16::push_back(
                    &raw mut (*this).stack_,
                    ContinuationRecord::ForJSArrayResume::<{ ContinuationRecord::kArrayResume_Holey_WithInterrupts }>(
                        internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_2b277::<
                            FixedArray,
                        >(elements),
                        i.wrapping_add(1),
                        length,
                    ),
                );
                SmallVector_ContinuationRecord_16::push_back(
                    &raw mut (*this).stack_,
                    ContinuationRecord::ForJSAny(obj, result),
                );
                return result;
            }
            SUCCESS | SLOW_PATH | EXCEPTION => return result,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArrayElement_2_0_FixedArray_Tagged_FixedArray_u32_u32_3099_2c28f(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        Self::internal_Separator_bool_80c51(this, i > 0);
        let obj = internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<JSAny>(
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                elements.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        // TrySerializeSimpleObject won't trigger GCs. See DisableGCMole scopes in
        // SerializeJSPrimitiveWrapper for explanation.
        let result = Self::internal_TrySerializeSimpleObject_Tagged_JSAny_b06c4(this, obj);
        match result {
            UNDEFINED => {
                Self::internal_AppendCStringLiteral_i8_array_ref_2294_88361::<5>(
                    this,
                    c"null".as_ptr() as *const [i8; 5],
                );
                return SUCCESS;
            }
            CHANGE_ENCODING => {
                SmallVector_ContinuationRecord_16::push_back(
                    &raw mut (*this).stack_,
                    ContinuationRecord::ForJSArrayResume::<{ ContinuationRecord::kArrayResume }>(
                        internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_2b277::<
                            FixedArray,
                        >(elements),
                        i.wrapping_add(1),
                        length,
                    ),
                );
                SmallVector_ContinuationRecord_16::push_back(
                    &raw mut (*this).stack_,
                    ContinuationRecord::ForSimpleObject(obj),
                );
                return result;
            }
            JS_OBJECT | JS_ARRAY => {
                SmallVector_ContinuationRecord_16::push_back(
                    &raw mut (*this).stack_,
                    ContinuationRecord::ForJSArrayResume::<{ ContinuationRecord::kArrayResume }>(
                        internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_2b277::<
                            FixedArray,
                        >(elements),
                        i.wrapping_add(1),
                        length,
                    ),
                );
                if result == JS_OBJECT {
                    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
                    let obj_result =
                        Self::internal_SerializeJSObject_Tagged_JSObject_DisallowGarbageCollection_ref_6fdf7(
                            this,
                            internal_Cast_T_SourceLocation_520_7b03b::<JSAny, JSObject>(
                                obj,
                                SourceLocation::CurrentIfDebug(),
                            ),
                            &raw const no_gc,
                        );
                    if obj_result == SUCCESS {
                        SmallVector_ContinuationRecord_16::base_pop_back_usize_7af63(&raw mut (*this).stack_, 1);
                    }
                    return obj_result;
                }
                SmallVector_ContinuationRecord_16::push_back(
                    &raw mut (*this).stack_,
                    ContinuationRecord::ForJSAny(obj, result),
                );
                return result;
            }
            SUCCESS | SLOW_PATH | EXCEPTION => return result,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArrayElement_2_1_FixedArray_Tagged_FixedArray_u32_u32_3099_24d36(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        Self::internal_Separator_bool_80c51(this, i > 0);
        let obj = internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<JSAny>(
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                elements.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        // TrySerializeSimpleObject won't trigger GCs. See DisableGCMole scopes in
        // SerializeJSPrimitiveWrapper for explanation.
        let result = Self::internal_TrySerializeSimpleObject_Tagged_JSAny_b06c4(this, obj);
        match result {
            UNDEFINED => {
                Self::internal_AppendCStringLiteral_i8_array_ref_2294_88361::<5>(
                    this,
                    c"null".as_ptr() as *const [i8; 5],
                );
                return SUCCESS;
            }
            CHANGE_ENCODING => {
                SmallVector_ContinuationRecord_16::push_back(
                    &raw mut (*this).stack_,
                    ContinuationRecord::ForJSArrayResume::<{ ContinuationRecord::kArrayResume_WithInterrupts }>(
                        internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_2b277::<
                            FixedArray,
                        >(elements),
                        i.wrapping_add(1),
                        length,
                    ),
                );
                SmallVector_ContinuationRecord_16::push_back(
                    &raw mut (*this).stack_,
                    ContinuationRecord::ForSimpleObject(obj),
                );
                return result;
            }
            JS_OBJECT | JS_ARRAY => {
                SmallVector_ContinuationRecord_16::push_back(
                    &raw mut (*this).stack_,
                    ContinuationRecord::ForJSArrayResume::<{ ContinuationRecord::kArrayResume_WithInterrupts }>(
                        internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_2b277::<
                            FixedArray,
                        >(elements),
                        i.wrapping_add(1),
                        length,
                    ),
                );
                SmallVector_ContinuationRecord_16::push_back(
                    &raw mut (*this).stack_,
                    ContinuationRecord::ForJSAny(obj, result),
                );
                return result;
            }
            SUCCESS | SLOW_PATH | EXCEPTION => return result,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn SerializeObject(
        this: *mut Self,
        object: internal_Tagged_351e1<JSAny, Tagged_Object>,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierResult {
        // Initial checks if using the fast-path is possible in general.
        if !object.base.base.internal_IsSmi_const_be119() && (IsJSObject(object.base) || IsJSArray(object.base)) {
            let obj = internal_Cast_T_SourceLocation_520_a53cd::<JSAny>(object, SourceLocation::CurrentIfDebug());
            // Load initial JSObject/JSArray prototypes from native context.
            let meta_map = HeapObject::map(HeapObject::map(obj.op_arrow()).op_arrow() as *const HeapObject);
            // Don't deal with context-less meta maps.
            if meta_map.base.base.op_eq::<1>(ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).meta_map().base.base.base)
            {
                return SLOW_PATH;
            }
            let native_context = Map::native_context(meta_map.op_arrow());
            (*this).initial_jsobject_proto_ =
                Context::initial_object_prototype(native_context.op_arrow() as *const Context).base;
            (*this).initial_jsarray_proto_ =
                Context::initial_array_prototype(native_context.op_arrow() as *const Context).base;
            // Prototypes don't have interesting properties (toJSON).
            if Map::may_have_interesting_properties(
                HeapObject::map((*this).initial_jsarray_proto_.op_arrow()).op_arrow(),
            ) {
                return SLOW_PATH;
            }
            if Map::may_have_interesting_properties(
                HeapObject::map((*this).initial_jsobject_proto_.op_arrow()).op_arrow(),
            ) {
                return SLOW_PATH;
            }
            // JSArray's prototype is the initial object prototype.
            let jsarray_proto_proto =
                Map::prototype(HeapObject::map((*this).initial_jsarray_proto_.op_arrow()).op_arrow()).base;
            if jsarray_proto_proto.base.op_ne::<1>((*this).initial_jsobject_proto_.base) {
                return SLOW_PATH;
            }
        }
        // TrySerializeSimpleObject won't trigger GCs. See DisableGCMole scopes in
        // SerializeJSPrimitiveWrapper for explanation.
        // Serialize object.
        let result = Self::internal_TrySerializeSimpleObject_Tagged_JSAny_b06c4(this, object);
        if result == CHANGE_ENCODING {
            SmallVector_ContinuationRecord_16::push_back(
                &raw mut (*this).stack_,
                ContinuationRecord::ForSimpleObject(object),
            );
            return result;
        }
        if result != JS_OBJECT && result != JS_ARRAY {
            return result;
        }
        Self::internal_SerializeObject_ContinuationRecord_DisallowGarbageCollection_re_f78d4(
            this,
            ContinuationRecord::ForJSAny(object, result),
            no_gc,
        )
    }

    pub unsafe fn internal_SerializeObject_ContinuationRecord_DisallowGarbageCollection_re_f78d4(
        this: *mut Self,
        mut cont: ContinuationRecord,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierResult {
        // GCMole doesn't handle kNoGC interrupts correctly.
        let mut interrupt_budget = kGlobalInterruptBudget;
        let mut result: FastJsonStringifierResult = 0;
        loop {
            interrupt_budget = interrupt_budget.wrapping_sub(1);
            if interrupt_budget == 0 {
                result = Self::HandleInterruptAndCheckCycle(this);
                if result != SUCCESS {
                    return result;
                }
                interrupt_budget = kGlobalInterruptBudget;
            }
            match ContinuationRecord::type_(&raw const cont) {
                ContinuationRecord::kObject => {
                    result = Self::internal_SerializeJSObject_Tagged_JSObject_DisallowGarbageCollection_ref_6fdf7(
                        this,
                        ContinuationRecord::js_object(&raw const cont),
                        no_gc,
                    );
                }
                ContinuationRecord::kObjectResume_Uninitialized => {
                    result = Self::internal_ResumeJSObject_3_Tagged_JSObject_u16_u16_u8_u8_Tagged_Descriptor_96fbe(
                        this,
                        ContinuationRecord::js_object(&raw const cont),
                        ContinuationRecord::object_descriptor_idx(&raw const cont),
                        ContinuationRecord::object_nof_descriptors(&raw const cont),
                        ContinuationRecord::object_in_object_properties(&raw const cont),
                        ContinuationRecord::object_in_object_properties_start(&raw const cont),
                        ContinuationRecord::object_descriptors(&raw const cont),
                        true,
                        no_gc,
                    );
                }
                ContinuationRecord::kObjectResume_FastIterable => {
                    result = Self::internal_ResumeJSObject_0_Tagged_JSObject_u16_u16_u8_u8_Tagged_Descriptor_3db8c(
                        this,
                        ContinuationRecord::js_object(&raw const cont),
                        ContinuationRecord::object_descriptor_idx(&raw const cont),
                        ContinuationRecord::object_nof_descriptors(&raw const cont),
                        ContinuationRecord::object_in_object_properties(&raw const cont),
                        ContinuationRecord::object_in_object_properties_start(&raw const cont),
                        ContinuationRecord::object_descriptors(&raw const cont),
                        true,
                        no_gc,
                    );
                }
                ContinuationRecord::kObjectResume_SlowIterable => {
                    result = Self::internal_ResumeJSObject_1_Tagged_JSObject_u16_u16_u8_u8_Tagged_Descriptor_b69b4(
                        this,
                        ContinuationRecord::js_object(&raw const cont),
                        ContinuationRecord::object_descriptor_idx(&raw const cont),
                        ContinuationRecord::object_nof_descriptors(&raw const cont),
                        ContinuationRecord::object_in_object_properties(&raw const cont),
                        ContinuationRecord::object_in_object_properties_start(&raw const cont),
                        ContinuationRecord::object_descriptors(&raw const cont),
                        true,
                        no_gc,
                    );
                }
                ContinuationRecord::kArray => {
                    result = Self::internal_SerializeJSArray_Tagged_JSArray_da665(
                        this,
                        ContinuationRecord::js_array(&raw const cont),
                    );
                }
                ContinuationRecord::kArrayResume => {
                    result = Self::internal_SerializeFixedArray_2_Tagged_FixedArrayBase_u32_u32_3083_c5745(
                        this,
                        ContinuationRecord::array_elements(&raw const cont),
                        ContinuationRecord::array_index(&raw const cont),
                        ContinuationRecord::array_length(&raw const cont),
                    );
                }
                ContinuationRecord::kArrayResume_Holey => {
                    result = Self::internal_SerializeFixedArray_3_Tagged_FixedArrayBase_u32_u32_3083_a452b(
                        this,
                        ContinuationRecord::array_elements(&raw const cont),
                        ContinuationRecord::array_index(&raw const cont),
                        ContinuationRecord::array_length(&raw const cont),
                    );
                }
                ContinuationRecord::kArrayResume_WithInterrupts => {
                    result =
                        Self::internal_SerializeFixedArrayWithInterruptCheck_2_Tagged_FixedArrayBase_u32_u32_3039_1bafc(
                            this,
                            ContinuationRecord::array_elements(&raw const cont),
                            ContinuationRecord::array_index(&raw const cont),
                            ContinuationRecord::array_length(&raw const cont),
                        );
                }
                ContinuationRecord::kArrayResume_Holey_WithInterrupts => {
                    result =
                        Self::internal_SerializeFixedArrayWithInterruptCheck_3_Tagged_FixedArrayBase_u32_u32_3039_c2639(
                            this,
                            ContinuationRecord::array_elements(&raw const cont),
                            ContinuationRecord::array_index(&raw const cont),
                            ContinuationRecord::array_length(&raw const cont),
                        );
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
            if result as i32 > JS_ARRAY as i32 {
                return result;
            }
            if SmallVector_ContinuationRecord_16::empty(&raw const (*this).stack_) {
                return SUCCESS;
            }
            cont = *SmallVector_ContinuationRecord_16::back(&raw mut (*this).stack_);
            SmallVector_ContinuationRecord_16::base_pop_back_usize_7af63(&raw mut (*this).stack_, 1);
        }
    }

    #[inline(always)]
    pub unsafe fn internal_AppendString_u8_u8_ptr_usize_DisallowGarbageCollection_ref_3407_712ce(
        this: *mut Self,
        chars: *const u8,
        length: usize,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        let kUseSimdLengthThreshold = (32 / size_of::<u8>()) as i32;
        if length >= kUseSimdLengthThreshold as usize {
            return Self::internal_AppendStringSIMD_u8_u8_ptr_usize_DisallowGarbageCollection_ref_3523_e1ba6(
                this, chars, length, no_gc,
            );
        }
        Self::internal_AppendStringSWAR_u8_u8_ptr_usize_usize_usize_DisallowGarbageCollect_776e9(
            this, chars, length, 0, 0, no_gc,
        )
    }

    #[inline(always)]
    pub unsafe fn internal_AppendStringNoEscapes_u8_u8_ptr_usize_DisallowGarbageCollection_ref_3419_eb16d(
        this: *mut Self,
        chars: *const u8,
        length: usize,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        OutBuffer::<u8>::internal_Append_u8_u8_ptr_usize_1861_d115b(&raw mut (*this).buffer_, chars, length);
    }

    #[inline(always)]
    pub unsafe fn internal_AppendEscapedChar_u8_u8_ptr_usize_usize_usize_3427_7d9aa(
        this: *mut Self,
        chars: *const u8,
        length: usize,
        i: usize,
        uncopied_src_index: usize,
    ) -> usize {
        let c = *chars.add(i);
        OutBuffer::<u8>::internal_Append_u8_u8_ptr_usize_1861_d115b(
            &raw mut (*this).buffer_,
            chars.add(uncopied_src_index),
            i.wrapping_sub(uncopied_src_index),
        );
        let _cmp = CmpLTImpl_u8_i32(c, 0x60);
        rt::check!(_cmp, V8_Fatal, c"c < 0x60");
        Self::internal_AppendCStringUnchecked_i8_ptr_d64e1(
            this,
            (*JsonEscapeTable.p()).offset((c as i32).wrapping_mul(kJsonEscapeTableEntrySize) as isize),
        );
        1
    }

    pub unsafe fn internal_AppendStringScalar_u8_u8_ptr_usize_usize_usize_DisallowGarbageCollect_dc20d(
        this: *mut Self,
        chars: *const u8,
        length: usize,
        start: usize,
        mut uncopied_src_index: usize,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        let mut needs_escaping = false;
        let mut i = start;
        while i < length {
            if DoNotEscape_u8(*chars.add(i)) {
                i = i.wrapping_add(1);
                continue;
            }
            needs_escaping = true;
            let advance = Self::internal_AppendEscapedChar_u8_u8_ptr_usize_usize_usize_3427_7d9aa(
                this,
                chars,
                length,
                i,
                uncopied_src_index,
            );
            i = i.wrapping_add(advance);
            uncopied_src_index = i;
        }
        if uncopied_src_index < length {
            OutBuffer::<u8>::internal_Append_u8_u8_ptr_usize_1861_d115b(
                &raw mut (*this).buffer_,
                chars.add(uncopied_src_index),
                length.wrapping_sub(uncopied_src_index),
            );
        }
        needs_escaping
    }

    #[inline(always)]
    pub unsafe fn internal_AppendStringSWAR_u8_u8_ptr_usize_usize_usize_DisallowGarbageCollect_776e9(
        this: *mut Self,
        chars: *const u8,
        length: usize,
        start: usize,
        uncopied_src_index: usize,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        let mut i = start;
        while i.wrapping_add(size_of::<u32>() / size_of::<u8>() - 1) < length {
            let packed = base_ReadUnalignedValue_usize_28_77a81::<u32>(chars.add(i) as usize);
            if NeedsEscape_u8_u32(packed) {
                return Self::internal_AppendStringScalar_u8_u8_ptr_usize_usize_usize_DisallowGarbageCollect_dc20d(
                    this,
                    chars,
                    length,
                    i,
                    uncopied_src_index,
                    *no_gc,
                );
            }
            i = i.wrapping_add(FastJsonStringifier_AppendStringSWAR_stride);
        }
        if i < length {
            if length.wrapping_sub(uncopied_src_index) >= FastJsonStringifier_AppendStringSWAR_stride {
                let tail = base_ReadUnalignedValue_usize_28_77a81::<u32>(
                    chars.add(length).offset((FastJsonStringifier_AppendStringSWAR_stride as isize).wrapping_neg())
                        as usize,
                );
                if NeedsEscape_u8_u32(tail) {
                    return Self::internal_AppendStringScalar_u8_u8_ptr_usize_usize_usize_DisallowGarbageCollect_dc20d(
                        this,
                        chars,
                        length,
                        i,
                        uncopied_src_index,
                        *no_gc,
                    );
                }
            } else {
                while i < length {
                    if !DoNotEscape_u8(*chars.add(i)) {
                        return Self::internal_AppendStringScalar_u8_u8_ptr_usize_usize_usize_DisallowGarbageCollect_dc20d(this, chars, length, i, uncopied_src_index, *no_gc);
                    }
                    i = i.wrapping_add(1);
                }
            }
        }
        if uncopied_src_index < length {
            OutBuffer::<u8>::internal_Append_u8_u8_ptr_usize_1861_d115b(
                &raw mut (*this).buffer_,
                chars.add(uncopied_src_index),
                length.wrapping_sub(uncopied_src_index),
            );
        }
        false
    }

    #[inline(always)]
    pub unsafe fn internal_AppendStringSIMD_u8_u8_ptr_usize_DisallowGarbageCollection_ref_3523_e1ba6(
        this: *mut Self,
        chars: *const u8,
        length: usize,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        let mut needs_escaping = false;
        let mut uncopied_src_index: usize = 0; // Index of first char not copied yet.
        let mut block = chars;
        let end = chars.add(length);
        let tag = rt::room!(Simd<u8, 16>);
        let mask_0x20 = Set_Simd_u8_16_0(tag, 0x20);
        let mask_0x22 = Set_Simd_u8_16_0(tag, 0x22);
        let mask_0x5c = Set_Simd_u8_16_0(tag, 0x5c);
        while block.add(FastJsonStringifier_AppendStringSIMD_stride - 1) < end {
            'next: {
                let input = LoadU::<u8, 16>(tag, block);
                // TODO(floitsch): use operators for the comparisons when they are available
                // on RISC-V.
                let has_lt_0x20 = Lt_Vec128_u8_16(input, mask_0x20);
                let has_0x22 = Eq_Vec128_u8_16(input, mask_0x22);
                let has_0x5c = Eq_Vec128_u8_16(input, mask_0x5c);
                let result = Or_1978::<u8, 16>(Or_1978::<u8, 16>(has_lt_0x20, has_0x22), has_0x5c);
                // No character that needs escaping found in block.
                if AllFalse_Simd_u8_16_0(tag, result) {
                    break 'next;
                }
                needs_escaping = true;
                let index = FindKnownFirstTrue_Simd_u8_16_0(tag, result);
                let char_index = (rt::ptr_diff(block, chars) as usize).wrapping_add(index);
                let advance = Self::internal_AppendEscapedChar_u8_u8_ptr_usize_usize_usize_3427_7d9aa(
                    this,
                    chars,
                    length,
                    char_index,
                    uncopied_src_index,
                );
                uncopied_src_index = char_index.wrapping_add(advance);
                // Advance to character after the one that was found to need escaping.
                block = block.add(index.wrapping_add(advance));
                // Subtract stride as it will be added again at the beginning of the loop.
                block = block.offset((FastJsonStringifier_AppendStringSIMD_stride as isize).wrapping_neg());
            }
            block = block.add(FastJsonStringifier_AppendStringSIMD_stride);
        }
        // Handle remaining characters.
        let start_index = rt::ptr_diff(block, chars) as usize;
        Self::internal_AppendStringSWAR_u8_u8_ptr_usize_usize_usize_DisallowGarbageCollect_776e9(
            this,
            chars,
            length,
            start_index,
            uncopied_src_index,
            no_gc,
        ) || needs_escaping
    }
}

impl FastJsonStringifier<u16> {
    #[inline]
    pub unsafe fn internal_CopyResultTo_u16_u16_ptr_2210_a4aae(this: *mut Self, out_buffer: *mut u16) {
        OutBuffer::<u16>::internal_CopyTo_u16_u16_ptr_1891_2d874(&raw mut (*this).buffer_, out_buffer);
    }

    #[inline(always)]
    pub unsafe fn internal_SeparatorUnchecked_bool_09edd(this: *mut Self, comma: bool) {
        if comma {
            Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b',' as i8);
        }
    }

    #[inline(always)]
    pub unsafe fn internal_Separator_bool_aa642(this: *mut Self, comma: bool) {
        if comma {
            Self::internal_AppendCharacter_i8_i8_2278_227ce(this, b',' as i8);
        }
    }

    #[inline(always)]
    pub unsafe fn internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this: *mut Self, c: i8) {
        OutBuffer::<u16>::internal_AppendCharacter_i8_i8_1854_bd076(&raw mut (*this).buffer_, c);
    }

    #[inline(always)]
    pub unsafe fn AppendCharacterUnchecked_u16(this: *mut Self, c: u16) {
        OutBuffer::<u16>::AppendCharacter_u16(&raw mut (*this).buffer_, c);
    }

    #[inline(always)]
    pub unsafe fn internal_AppendCharacter_i8_i8_2278_227ce(this: *mut Self, c: i8) {
        Self::EnsureCapacity(this, 1);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, c);
    }

    #[inline(always)]
    pub unsafe fn internal_AppendCStringUnchecked_i8_ptr_usize_ba918(this: *mut Self, chars: *const i8, len: usize) {
        OutBuffer::<u16>::internal_Append_u8_u8_ptr_usize_1861_b745c(&raw mut (*this).buffer_, chars as *const u8, len);
    }

    #[inline(always)]
    pub unsafe fn internal_AppendCStringUnchecked_i8_ptr_87976(this: *mut Self, chars: *const i8) {
        Self::internal_AppendCStringUnchecked_i8_ptr_usize_ba918(this, chars, rt::strlen(chars));
    }

    #[inline(always)]
    pub unsafe fn AppendStringUnchecked(this: *mut Self, str_: basic_string_view<i8, char_traits_i8>) {
        Self::internal_AppendCStringUnchecked_i8_ptr_usize_ba918(this, str_.data(), str_.length());
    }

    #[inline(always)]
    pub unsafe fn internal_AppendCString_i8_ptr_usize_3333d(
        this: *mut Self,
        chars: *const i8,
        len: usize,
    ) -> FastJsonStringifierResult {
        if !Self::EnsureCapacity(this, len) {
            return SLOW_PATH;
        }
        Self::internal_AppendCStringUnchecked_i8_ptr_usize_ba918(this, chars, len);
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn internal_AppendString_string_view_0cc82(
        this: *mut Self,
        str_: basic_string_view<i8, char_traits_i8>,
    ) -> FastJsonStringifierResult {
        Self::internal_AppendCString_i8_ptr_usize_3333d(this, str_.data(), str_.length())
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeSmi_Tagged_Smi_57a3b(this: *mut Self, object: Tagged_Smi) {
        // sizeof(string) includes \0.
        rt::local!(chars, [i8; 11]);
        let buffer = base_Vector_02473::<i8>::new_T_usize(
            chars as *mut i8,
            FastJsonStringifier_SerializeSmi_kBufferSize as usize,
        );
        let str_ = IntToStringView(object.value(), buffer);
        Self::internal_AppendString_string_view_0cc82(this, str_);
    }

    pub unsafe fn internal_SerializeDouble_f64_b07c6(this: *mut Self, number: f64) {
        if isinf_f64(number) || isnan_f64(number) {
            Self::internal_AppendCStringLiteral_i8_array_ref_2294_4a6a1::<5>(this, c"null".as_ptr() as *const [i8; 5]);
            return;
        }
        rt::local!(chars, [i8; 100]);
        let buffer = base_Vector_02473::<i8>::new_T_usize(
            chars as *mut i8,
            FastJsonStringifier_SerializeDouble_kBufferSize as usize,
        );
        let str_ = DoubleToStringView(number, buffer);
        Self::internal_AppendString_string_view_0cc82(this, str_);
    }

    pub unsafe fn internal_SerializeObjectKey_0_Tagged_String__bool_DisallowGarbageCollection_r_2341c(
        this: *mut Self,
        key: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        comma: bool,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierObjectKeyResult {
        // This is slightly faster than the switch over instance types.
        let roots = ReadOnlyRoots::new_Isolate_ptr((*this).isolate_);
        let map = HeapObject::map(key.op_arrow() as *const HeapObject);
        if map.base.base.op_eq::<1>(roots.internalized_one_byte_string_map().base.base.base) {
            return Self::internal_SerializeObjectKey_SeqOneByteString_0_Tagged_String__bool_DisallowGarbageCollection_r_5919c(this, key, comma, no_gc);
        } else if map.base.base.op_eq::<1>(roots.external_internalized_one_byte_string_map().base.base.base)
            || map.base.base.op_eq::<1>(roots.uncached_external_internalized_one_byte_string_map().base.base.base)
        {
            return Self::internal_SerializeObjectKey_ExternalOneByteString_0_Tagged_String__bool_DisallowGarbageCollection_r_4baa8(this, key, comma, no_gc);
        } else if map.base.base.op_eq::<1>(roots.internalized_two_byte_string_map().base.base.base) {
            return Self::SerializeObjectKey_SeqTwoByteString_0(this, key, comma, no_gc);
        } else if map.base.base.op_eq::<1>(roots.external_internalized_two_byte_string_map().base.base.base)
            || map.base.base.op_eq::<1>(roots.uncached_external_internalized_two_byte_string_map().base.base.base)
        {
            return Self::SerializeObjectKey_ExternalTwoByteString_0(this, key, comma, no_gc);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn internal_SerializeObjectKey_1_Tagged_String__bool_DisallowGarbageCollection_r_e1c61(
        this: *mut Self,
        key: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        comma: bool,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierObjectKeyResult {
        // This is slightly faster than the switch over instance types.
        let roots = ReadOnlyRoots::new_Isolate_ptr((*this).isolate_);
        let map = HeapObject::map(key.op_arrow() as *const HeapObject);
        if map.base.base.op_eq::<1>(roots.internalized_one_byte_string_map().base.base.base) {
            return Self::internal_SerializeObjectKey_SeqOneByteString_1_Tagged_String__bool_DisallowGarbageCollection_r_79c10(this, key, comma, no_gc);
        } else if map.base.base.op_eq::<1>(roots.external_internalized_one_byte_string_map().base.base.base)
            || map.base.base.op_eq::<1>(roots.uncached_external_internalized_one_byte_string_map().base.base.base)
        {
            return Self::internal_SerializeObjectKey_ExternalOneByteString_1_Tagged_String__bool_DisallowGarbageCollection_r_9556b(this, key, comma, no_gc);
        } else if map.base.base.op_eq::<1>(roots.internalized_two_byte_string_map().base.base.base) {
            return Self::SerializeObjectKey_SeqTwoByteString_1(this, key, comma, no_gc);
        } else if map.base.base.op_eq::<1>(roots.external_internalized_two_byte_string_map().base.base.base)
            || map.base.base.op_eq::<1>(roots.uncached_external_internalized_two_byte_string_map().base.base.base)
        {
            return Self::SerializeObjectKey_ExternalTwoByteString_1(this, key, comma, no_gc);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn internal_SerializeObjectKey_ExternalOneByteString_0_Tagged_String__bool_DisallowGarbageCollection_r_4baa8(
        this: *mut Self,
        obj: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        comma: bool,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierObjectKeyResult {
        let string = internal_Cast_T_SourceLocation_520_d1ea1::<String_, ExternalOneByteString>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let chars = ExternalOneByteString::GetChars(string.op_arrow());
        let length = String_::length(string.op_arrow() as *const String_);
        let mut max_length = MaxEscapedStringLength(length as usize);
        max_length = max_length.wrapping_add(4);
        if !Self::EnsureCapacity(this, max_length) {
            return fast_json_stringifier_object_key_result::kSlowPath;
        }
        Self::internal_SeparatorUnchecked_bool_09edd(this, comma);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b'"' as i8);
        let needs_escaping = Self::internal_AppendString_u8_u8_ptr_usize_DisallowGarbageCollection_ref_3407_7c293(
            this,
            chars,
            length as usize,
            no_gc,
        );
        let result: FastJsonStringifierObjectKeyResult = if size_of::<u8>() == 1 && !needs_escaping {
            fast_json_stringifier_object_key_result::kSuccess
        } else {
            fast_json_stringifier_object_key_result::kSlowKey
        };
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b'"' as i8);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b':' as i8);
        result
    }

    pub unsafe fn internal_SerializeObjectKey_ExternalOneByteString_1_Tagged_String__bool_DisallowGarbageCollection_r_9556b(
        this: *mut Self,
        obj: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        comma: bool,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierObjectKeyResult {
        let string = internal_Cast_T_SourceLocation_520_d1ea1::<String_, ExternalOneByteString>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let chars = ExternalOneByteString::GetChars(string.op_arrow());
        let length = String_::length(string.op_arrow() as *const String_);
        let mut max_length = length as usize;
        max_length = max_length.wrapping_add(4);
        if !Self::EnsureCapacity(this, max_length) {
            return fast_json_stringifier_object_key_result::kSlowPath;
        }
        Self::internal_SeparatorUnchecked_bool_09edd(this, comma);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b'"' as i8);
        Self::internal_AppendStringNoEscapes_u8_u8_ptr_usize_DisallowGarbageCollection_ref_3419_d78a2(
            this,
            chars,
            length as usize,
            *no_gc,
        );
        let result = fast_json_stringifier_object_key_result::kSuccess;
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b'"' as i8);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b':' as i8);
        result
    }

    pub unsafe fn SerializeObjectKey_ExternalTwoByteString_0(
        this: *mut Self,
        obj: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        comma: bool,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierObjectKeyResult {
        let string = internal_Cast_T_SourceLocation_520_d1ea1::<String_, ExternalTwoByteString>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let chars = ExternalTwoByteString::GetChars(string.op_arrow());
        let length = String_::length(string.op_arrow() as *const String_);
        let mut max_length = MaxEscapedStringLength(length as usize);
        max_length = max_length.wrapping_add(4);
        if !Self::EnsureCapacity(this, max_length) {
            return fast_json_stringifier_object_key_result::kSlowPath;
        }
        Self::internal_SeparatorUnchecked_bool_09edd(this, comma);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b'"' as i8);
        let needs_escaping = Self::AppendString_u16(this, chars, length as usize, no_gc);
        let result: FastJsonStringifierObjectKeyResult = if size_of::<u16>() == 1 && !needs_escaping {
            fast_json_stringifier_object_key_result::kSuccess
        } else {
            fast_json_stringifier_object_key_result::kSlowKey
        };
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b'"' as i8);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b':' as i8);
        result
    }

    pub unsafe fn SerializeObjectKey_ExternalTwoByteString_1(
        this: *mut Self,
        obj: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        comma: bool,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierObjectKeyResult {
        let string = internal_Cast_T_SourceLocation_520_d1ea1::<String_, ExternalTwoByteString>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let chars = ExternalTwoByteString::GetChars(string.op_arrow());
        let length = String_::length(string.op_arrow() as *const String_);
        let mut max_length = length as usize;
        max_length = max_length.wrapping_add(4);
        if !Self::EnsureCapacity(this, max_length) {
            return fast_json_stringifier_object_key_result::kSlowPath;
        }
        Self::internal_SeparatorUnchecked_bool_09edd(this, comma);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b'"' as i8);
        Self::AppendStringNoEscapes_u16(this, chars, length as usize, *no_gc);
        let result = fast_json_stringifier_object_key_result::kSuccess;
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b'"' as i8);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b':' as i8);
        result
    }

    pub unsafe fn internal_SerializeObjectKey_SeqOneByteString_0_Tagged_String__bool_DisallowGarbageCollection_r_5919c(
        this: *mut Self,
        obj: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        comma: bool,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierObjectKeyResult {
        let string = internal_Cast_T_SourceLocation_520_d1ea1::<String_, SeqOneByteString>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let chars: *const u8 = SeqOneByteString::GetChars(string.op_arrow(), *no_gc);
        let length = String_::length(string.op_arrow() as *const String_);
        let mut max_length = MaxEscapedStringLength(length as usize);
        max_length = max_length.wrapping_add(4);
        if !Self::EnsureCapacity(this, max_length) {
            return fast_json_stringifier_object_key_result::kSlowPath;
        }
        Self::internal_SeparatorUnchecked_bool_09edd(this, comma);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b'"' as i8);
        let needs_escaping = Self::internal_AppendString_u8_u8_ptr_usize_DisallowGarbageCollection_ref_3407_7c293(
            this,
            chars,
            length as usize,
            no_gc,
        );
        let result: FastJsonStringifierObjectKeyResult = if size_of::<u8>() == 1 && !needs_escaping {
            fast_json_stringifier_object_key_result::kSuccess
        } else {
            fast_json_stringifier_object_key_result::kSlowKey
        };
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b'"' as i8);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b':' as i8);
        result
    }

    pub unsafe fn internal_SerializeObjectKey_SeqOneByteString_1_Tagged_String__bool_DisallowGarbageCollection_r_79c10(
        this: *mut Self,
        obj: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        comma: bool,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierObjectKeyResult {
        let string = internal_Cast_T_SourceLocation_520_d1ea1::<String_, SeqOneByteString>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let chars: *const u8 = SeqOneByteString::GetChars(string.op_arrow(), *no_gc);
        let length = String_::length(string.op_arrow() as *const String_);
        let mut max_length = length as usize;
        max_length = max_length.wrapping_add(4);
        if !Self::EnsureCapacity(this, max_length) {
            return fast_json_stringifier_object_key_result::kSlowPath;
        }
        Self::internal_SeparatorUnchecked_bool_09edd(this, comma);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b'"' as i8);
        Self::internal_AppendStringNoEscapes_u8_u8_ptr_usize_DisallowGarbageCollection_ref_3419_d78a2(
            this,
            chars,
            length as usize,
            *no_gc,
        );
        let result = fast_json_stringifier_object_key_result::kSuccess;
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b'"' as i8);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b':' as i8);
        result
    }

    pub unsafe fn SerializeObjectKey_SeqTwoByteString_0(
        this: *mut Self,
        obj: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        comma: bool,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierObjectKeyResult {
        let string = internal_Cast_T_SourceLocation_520_d1ea1::<String_, SeqTwoByteString>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let chars: *const u16 = SeqTwoByteString::GetChars(string.op_arrow(), *no_gc);
        let length = String_::length(string.op_arrow() as *const String_);
        let mut max_length = MaxEscapedStringLength(length as usize);
        max_length = max_length.wrapping_add(4);
        if !Self::EnsureCapacity(this, max_length) {
            return fast_json_stringifier_object_key_result::kSlowPath;
        }
        Self::internal_SeparatorUnchecked_bool_09edd(this, comma);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b'"' as i8);
        let needs_escaping = Self::AppendString_u16(this, chars, length as usize, no_gc);
        let result: FastJsonStringifierObjectKeyResult = if size_of::<u16>() == 1 && !needs_escaping {
            fast_json_stringifier_object_key_result::kSuccess
        } else {
            fast_json_stringifier_object_key_result::kSlowKey
        };
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b'"' as i8);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b':' as i8);
        result
    }

    pub unsafe fn SerializeObjectKey_SeqTwoByteString_1(
        this: *mut Self,
        obj: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        comma: bool,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierObjectKeyResult {
        let string = internal_Cast_T_SourceLocation_520_d1ea1::<String_, SeqTwoByteString>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let chars: *const u16 = SeqTwoByteString::GetChars(string.op_arrow(), *no_gc);
        let length = String_::length(string.op_arrow() as *const String_);
        let mut max_length = length as usize;
        max_length = max_length.wrapping_add(4);
        if !Self::EnsureCapacity(this, max_length) {
            return fast_json_stringifier_object_key_result::kSlowPath;
        }
        Self::internal_SeparatorUnchecked_bool_09edd(this, comma);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b'"' as i8);
        Self::AppendStringNoEscapes_u16(this, chars, length as usize, *no_gc);
        let result = fast_json_stringifier_object_key_result::kSuccess;
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b'"' as i8);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b':' as i8);
        result
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeString_ExternalOneByteString_Tagged_HeapObject_DisallowGarbageCollection_ref_f8660(
        this: *mut Self,
        obj: Tagged_HeapObject,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierResult {
        let string = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ExternalOneByteString>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let chars = ExternalOneByteString::GetChars(string.op_arrow());
        let length = String_::length(string.op_arrow() as *const String_);
        // 2x double quote
        let max_length = MaxEscapedStringLength(length as usize).wrapping_add(2);
        if !Self::EnsureCapacity(this, max_length) {
            return SLOW_PATH;
        }
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b'"' as i8);
        Self::internal_AppendString_u8_u8_ptr_usize_DisallowGarbageCollection_ref_3407_7c293(
            this,
            chars,
            length as usize,
            no_gc,
        );
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b'"' as i8);
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn SerializeString_ExternalTwoByteString(
        this: *mut Self,
        obj: Tagged_HeapObject,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierResult {
        let string = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ExternalTwoByteString>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let chars = ExternalTwoByteString::GetChars(string.op_arrow());
        let length = String_::length(string.op_arrow() as *const String_);
        // 2x double quote
        let max_length = MaxEscapedStringLength(length as usize).wrapping_add(2);
        if !Self::EnsureCapacity(this, max_length) {
            return SLOW_PATH;
        }
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b'"' as i8);
        Self::AppendString_u16(this, chars, length as usize, no_gc);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b'"' as i8);
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeString_SeqOneByteString_Tagged_HeapObject_DisallowGarbageCollection_ref_45ea3(
        this: *mut Self,
        obj: Tagged_HeapObject,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierResult {
        let string = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SeqOneByteString>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let chars: *const u8 = SeqOneByteString::GetChars(string.op_arrow(), *no_gc);
        let length = String_::length(string.op_arrow() as *const String_);
        // 2x double quote
        let max_length = MaxEscapedStringLength(length as usize).wrapping_add(2);
        if !Self::EnsureCapacity(this, max_length) {
            return SLOW_PATH;
        }
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b'"' as i8);
        Self::internal_AppendString_u8_u8_ptr_usize_DisallowGarbageCollection_ref_3407_7c293(
            this,
            chars,
            length as usize,
            no_gc,
        );
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b'"' as i8);
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn SerializeString_SeqTwoByteString(
        this: *mut Self,
        obj: Tagged_HeapObject,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierResult {
        let string = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SeqTwoByteString>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let chars: *const u16 = SeqTwoByteString::GetChars(string.op_arrow(), *no_gc);
        let length = String_::length(string.op_arrow() as *const String_);
        // 2x double quote
        let max_length = MaxEscapedStringLength(length as usize).wrapping_add(2);
        if !Self::EnsureCapacity(this, max_length) {
            return SLOW_PATH;
        }
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b'"' as i8);
        Self::AppendString_u16(this, chars, length as usize, no_gc);
        Self::internal_AppendCharacterUnchecked_i8_i8_2274_7c851(this, b'"' as i8);
        SUCCESS
    }

    pub unsafe fn internal_TrySerializeSimpleObject_Tagged_JSAny_478df(
        this: *mut Self,
        object: internal_Tagged_351e1<JSAny, Tagged_Object>,
    ) -> FastJsonStringifierResult {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        // GCMole doesn't handle kNoGC interrupts correctly.
        if IsSmi_Tagged_Object(object.base) {
            Self::internal_SerializeSmi_Tagged_Smi_57a3b(
                this,
                internal_Cast_T_SourceLocation_520_16ead::<JSAny>(object, SourceLocation::CurrentIfDebug()),
            );
            return SUCCESS;
        }
        let obj = internal_Cast_T_SourceLocation_520_a53cd::<JSAny>(object, SourceLocation::CurrentIfDebug());
        let map = HeapObject::map(obj.op_arrow());
        let instance_type = Map::instance_type(map.op_arrow());
        match instance_type {
            instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE | instance_types::SEQ_ONE_BYTE_STRING_TYPE => Self::internal_SerializeString_SeqOneByteString_Tagged_HeapObject_DisallowGarbageCollection_ref_45ea3(this, obj, &raw const no_gc),
            instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE | instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE | instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE | instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => Self::internal_SerializeString_ExternalOneByteString_Tagged_HeapObject_DisallowGarbageCollection_ref_f8660(this, obj, &raw const no_gc),
            instance_types::THIN_ONE_BYTE_STRING_TYPE => {
                let actual = internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<InternalizedString>(ThinString::actual(internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ThinString>(obj, SourceLocation::CurrentIfDebug()).op_arrow()));
                if IsExternalString_Tagged_HeapObject(actual.base) { Self::internal_SerializeString_ExternalOneByteString_Tagged_HeapObject_DisallowGarbageCollection_ref_f8660(this, actual.base, &raw const no_gc) } else { Self::internal_SerializeString_SeqOneByteString_Tagged_HeapObject_DisallowGarbageCollection_ref_45ea3(this, actual.base, &raw const no_gc) }
            }
            instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE | instance_types::SEQ_TWO_BYTE_STRING_TYPE => Self::SerializeString_SeqTwoByteString(this, obj, &raw const no_gc),
            instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE | instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE | instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE | instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => Self::SerializeString_ExternalTwoByteString(this, obj, &raw const no_gc),
            instance_types::THIN_TWO_BYTE_STRING_TYPE => {
                let actual = internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<InternalizedString>(ThinString::actual(internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ThinString>(obj, SourceLocation::CurrentIfDebug()).op_arrow()));
                if IsExternalString_Tagged_HeapObject(actual.base) { Self::SerializeString_ExternalTwoByteString(this, actual.base, &raw const no_gc) } else { Self::SerializeString_SeqTwoByteString(this, actual.base, &raw const no_gc) }
            }
            instance_types::HEAP_NUMBER_TYPE => {
                Self::internal_SerializeDouble_f64_b07c6(this, HeapNumber::value(internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<HeapNumber>(obj, SourceLocation::CurrentIfDebug()).op_arrow()));
                SUCCESS
            }
            instance_types::ODDBALL_TYPE => match Oddball::kind(internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Oddball>(obj, SourceLocation::CurrentIfDebug()).op_arrow()) {
                Oddball::kFalse => {
                    Self::internal_AppendCStringLiteral_i8_array_ref_2294_4a6a1::<6>(this, c"false".as_ptr() as *const [i8; 6]);
                    SUCCESS
                }
                Oddball::kTrue => {
                    Self::internal_AppendCStringLiteral_i8_array_ref_2294_4a6a1::<5>(this, c"true".as_ptr() as *const [i8; 5]);
                    SUCCESS
                }
                Oddball::kNull => {
                    Self::internal_AppendCStringLiteral_i8_array_ref_2294_4a6a1::<5>(this, c"null".as_ptr() as *const [i8; 5]);
                    SUCCESS
                }
                _ => UNDEFINED,
            }
            instance_types::SYMBOL_TYPE => UNDEFINED,
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE => Self::internal_SerializeJSPrimitiveWrapper_Tagged_JSPrimitiveWrapper_DisallowGarbageCollec_834b8(this, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSPrimitiveWrapper>(obj, SourceLocation::CurrentIfDebug()), &raw const no_gc),
            instance_types::JS_OBJECT_TYPE => JS_OBJECT,
            instance_types::JS_ARRAY_TYPE => JS_ARRAY,
            _ => SLOW_PATH,
        }
    }

    #[inline(never)]
    pub unsafe fn internal_SerializeJSPrimitiveWrapper_Tagged_JSPrimitiveWrapper_DisallowGarbageCollec_834b8(
        this: *mut Self,
        obj: internal_Tagged_c3d49<JSPrimitiveWrapper, Tagged_HeapObject>,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierResult {
        // TODO(pthier): Consider extending IsStringWrapperToPrimitive to also cover
        // toString() and all JSPrimitiveWrappers to avoid some of the checks here.
        if MayHaveInterestingProperties(
            (*this).isolate_,
            internal_Tagged_c3d49::<JSReceiver, Tagged_HeapObject>::internal_new_T_768_2b277::<JSPrimitiveWrapper>(obj),
        ) {
            return SLOW_PATH;
        }
        let raw = JSPrimitiveWrapper::value(obj.op_arrow());
        if IsSymbol(raw.base) {
            // Symbol object wrapper is treated as a regular object.
            let map = HeapObject::map(obj.op_arrow() as *const HeapObject);
            // Check that object has no own properties.
            if !JSReceiver::HasFastProperties(obj.op_arrow() as *const JSReceiver) {
                return SLOW_PATH;
            }
            if Map::NumberOfOwnDescriptors(map.op_arrow()) != 0 {
                return SLOW_PATH;
            }
            // Check that object has no elements.
            let roots = ReadOnlyRoots::new_Isolate_ptr((*this).isolate_);
            let elements = JSObject::elements(obj.op_arrow() as *const JSObject);
            if elements.base.base.op_ne::<1>(roots.empty_fixed_array().base.base.base)
                && elements.base.base.op_ne::<1>(roots.empty_slow_element_dictionary().base.base.base)
            {
                return SLOW_PATH;
            }
            Self::internal_AppendCStringLiteral_i8_array_ref_2294_4a6a1::<3>(this, c"{}".as_ptr() as *const [i8; 3]);
            return SUCCESS;
        } else if IsString(raw.base) {
            if !Protectors::IsStringWrapperToPrimitiveIntact((*this).isolate_) {
                return SLOW_PATH;
            }
            // We only fetch data properties in GetBuiltin, but GCMole doesn't know
            // that and assumes GCs can happen.
            // Check that toString() on the prototype chain is the expected builtin.
            if GetBuiltin(
                (*this).isolate_,
                internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::internal_new_T_768_2b277::<JSPrimitiveWrapper>(
                    obj,
                ),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_toString_string_ccdce(
                        Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                    ),
                ),
            ) != builtin::StringPrototypeToString
            {
                return SLOW_PATH;
            }
            let mut string =
                internal_Cast_T_SourceLocation_520_7b03b::<JSAny, String_>(raw, SourceLocation::CurrentIfDebug());
            loop {
                let result = String_::DispatchToSpecificType_188d(
                    string.op_arrow(),
                    &mut Overload_Lambda_Lambda_6b78::new(
                        FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2745::<u16> { no_gc, this_: this },
                        FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2748::<u16> { no_gc, this_: this },
                        FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2751::<u16> { no_gc, this_: this },
                        FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2754::<u16> { no_gc, this_: this },
                        FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2757::<u16> {
                            string: &raw mut string,
                            _of: std::marker::PhantomData,
                        },
                        FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2763::<u16> {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        },
                        FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2764::<u16> {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
                if result != UNDEFINED {
                    return result;
                }
            }
        } else if IsNumber(raw.base) {
            // We only fetch data properties in GetBuiltin, but GCMole doesn't know
            // that and assumes GCs can happen.
            // Check that valueOf() on the prototype chain is the expected builtin.
            if GetBuiltin(
                (*this).isolate_,
                internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::internal_new_T_768_2b277::<JSPrimitiveWrapper>(
                    obj,
                ),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_valueOf_string_2e04c(
                        Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                    ),
                ),
            ) != builtin::NumberPrototypeValueOf
            {
                return SLOW_PATH;
            }
            if IsSmi_Tagged_Object(raw.base) {
                Self::internal_SerializeSmi_Tagged_Smi_57a3b(
                    this,
                    internal_Cast_T_SourceLocation_520_16ead::<JSAny>(raw, SourceLocation::CurrentIfDebug()),
                );
                return SUCCESS;
            }
            Self::internal_SerializeDouble_f64_b07c6(
                this,
                HeapNumber::value(
                    internal_Cast_T_SourceLocation_520_7b03b::<JSAny, HeapNumber>(
                        raw,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ),
            );
            return SUCCESS;
        } else if IsBoolean(raw.base) {
            if IsTrue(raw.base) {
                Self::internal_AppendCStringLiteral_i8_array_ref_2294_4a6a1::<5>(
                    this,
                    c"true".as_ptr() as *const [i8; 5],
                );
            } else {
                Self::internal_AppendCStringLiteral_i8_array_ref_2294_4a6a1::<6>(
                    this,
                    c"false".as_ptr() as *const [i8; 6],
                );
            }
            return SUCCESS;
        } else if IsBigInt(raw.base) {
            return SLOW_PATH;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeJSObject_Tagged_JSObject_DisallowGarbageCollection_ref_53f43(
        this: *mut Self,
        obj: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierResult {
        let map = HeapObject::map(obj.op_arrow() as *const HeapObject);
        if !CanFastSerializeJSObjectFastPath(obj, (*this).initial_jsobject_proto_, map, (*this).isolate_) {
            return SLOW_PATH;
        }
        Self::internal_AppendCharacter_i8_i8_2278_227ce(this, b'{' as i8);
        let nof_descriptors = Map::NumberOfOwnDescriptors(map.op_arrow()) as u16;
        let in_object_properties = Map::GetInObjectProperties(map.op_arrow()) as u8;
        let in_object_properties_start = Map::GetInObjectPropertiesStartInWords(map.op_arrow());
        let descriptors = Map::instance_descriptors(map.op_arrow());
        let fast_iterable_state = DescriptorArray::fast_iterable(descriptors.op_arrow());
        match fast_iterable_state {
            descriptor_array_fast_iterable_state::kUnknown => {
                return Self::internal_ResumeJSObject_3_Tagged_JSObject_u16_u16_u8_u8_Tagged_Descriptor_e3286(
                    this,
                    obj,
                    0,
                    nof_descriptors,
                    in_object_properties,
                    in_object_properties_start,
                    descriptors,
                    false,
                    no_gc,
                );
            }
            descriptor_array_fast_iterable_state::kJsonFast => {
                return Self::internal_ResumeJSObject_0_Tagged_JSObject_u16_u16_u8_u8_Tagged_Descriptor_9732e(
                    this,
                    obj,
                    0,
                    nof_descriptors,
                    in_object_properties,
                    in_object_properties_start,
                    descriptors,
                    false,
                    no_gc,
                );
            }
            descriptor_array_fast_iterable_state::kJsonSlow => {
                return Self::internal_ResumeJSObject_1_Tagged_JSObject_u16_u16_u8_u8_Tagged_Descriptor_0c635(
                    this,
                    obj,
                    0,
                    nof_descriptors,
                    in_object_properties,
                    in_object_properties_start,
                    descriptors,
                    false,
                    no_gc,
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn internal_ResumeJSObject_0_Tagged_JSObject_u16_u16_u8_u8_Tagged_Descriptor_9732e(
        this: *mut Self,
        obj: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
        start_descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: internal_Tagged_c3d49<DescriptorArray, Tagged_HeapObject>,
        mut comma: bool,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierResult {
        let mut range = InternalIndex_Range::new_usize(start_descriptor_idx as usize, nof_descriptors as usize);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range);
        let end_1 = InternalIndex_Range::end(&raw mut range);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                // We don't deal with dictionary mode objects on the fast-path, so the index
                // is guaranteed to be less than uint16_t::max.
                let descriptor_idx = i.as_uint32() as u16;
                let name = DescriptorArray::GetKey(descriptors.op_arrow(), i);
                // Load the property using the descriptor index as the property index,
                // avoiding the need to read the property details.
                let mut property_index = descriptor_idx as i32;
                let is_inobject = property_index < in_object_properties as i32;
                let property: internal_Tagged_351e1<JSAny, Tagged_Object> = if is_inobject {
                    let offset =
                        (in_object_properties_start as i32).wrapping_add(property_index).wrapping_mul(kTaggedSize);
                    TaggedField_JSAny::internal_Relaxed_Load_Tagged_HeapObject_i32_a9f93(obj.base, offset)
                } else {
                    property_index = property_index.wrapping_sub(in_object_properties as i32);
                    internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<JSAny>(
                        PropertyArray::get(
                            JSReceiver::property_array(obj.op_arrow() as *const JSReceiver).op_arrow(),
                            property_index,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    )
                };
                let key_name =
                    internal_Cast_T_SourceLocation_520_d1ea1::<Name, String_>(name, SourceLocation::CurrentIfDebug());
                if IsUndefined(property.base) || IsSymbol(property.base) {
                    break 'next;
                }
                let key_result =
                    Self::internal_SerializeObjectKey_1_Tagged_String__bool_DisallowGarbageCollection_r_e1c61(
                        this, key_name, comma, no_gc,
                    );
                // TrySerializeSimpleObject won't trigger GCs. See DisableGCMole scopes in
                // SerializeJSPrimitiveWrapper for explanation.
                let result = Self::internal_TrySerializeSimpleObject_Tagged_JSAny_478df(this, property);
                match result {
                    SUCCESS => {
                        comma = true;
                    }
                    UNDEFINED => {}
                    JS_OBJECT | JS_ARRAY => {
                        SmallVector_ContinuationRecord_16::push_back(
                            &raw mut (*this).stack_,
                            ContinuationRecord::ForJSObjectResume::<0>(
                                internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_T_674_97d97::<JSObject>(
                                    obj,
                                ),
                                descriptor_idx.wrapping_add(1),
                                nof_descriptors,
                                in_object_properties,
                                in_object_properties_start,
                                descriptors,
                            ),
                        );
                        SmallVector_ContinuationRecord_16::push_back(
                            &raw mut (*this).stack_,
                            ContinuationRecord::ForJSAny(property, result),
                        );
                        return result;
                    }
                    CHANGE_ENCODING => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    SLOW_PATH | EXCEPTION => return result,
                    _ => {}
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::internal_AppendCharacter_i8_i8_2278_227ce(this, b'}' as i8);
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn internal_ResumeJSObject_1_Tagged_JSObject_u16_u16_u8_u8_Tagged_Descriptor_0c635(
        this: *mut Self,
        obj: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
        start_descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: internal_Tagged_c3d49<DescriptorArray, Tagged_HeapObject>,
        mut comma: bool,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierResult {
        let mut range = InternalIndex_Range::new_usize(start_descriptor_idx as usize, nof_descriptors as usize);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range);
        let end_1 = InternalIndex_Range::end(&raw mut range);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                // We don't deal with dictionary mode objects on the fast-path, so the index
                // is guaranteed to be less than uint16_t::max.
                let descriptor_idx = i.as_uint32() as u16;
                let name = DescriptorArray::GetKey(descriptors.op_arrow(), i);
                if IsSymbol_Tagged_HeapObject(name.base) {
                    break 'next;
                }
                let details = DescriptorArray::GetDetails(descriptors.op_arrow(), i);
                if details.IsDontEnum() {
                    break 'next;
                }
                if details.location() != property_location::kField {
                    DescriptorArray::set_fast_iterable(
                        descriptors.op_arrow(),
                        descriptor_array_fast_iterable_state::kJsonSlow,
                    );
                    return SLOW_PATH;
                }
                // Load the property using the offset stored in the property details.
                let mut storage = obj.base;
                if !details.is_in_object() {
                    storage = JSReceiver::property_array(obj.op_arrow() as *const JSReceiver).base;
                }
                let offset = (details.field_offset() as i32).wrapping_mul(kTaggedSize);
                let property = TaggedField_JSAny::internal_Relaxed_Load_Tagged_HeapObject_i32_a9f93(storage, offset);
                let key_name =
                    internal_Cast_T_SourceLocation_520_d1ea1::<Name, String_>(name, SourceLocation::CurrentIfDebug());
                if IsUndefined(property.base) || IsSymbol(property.base) {
                    break 'next;
                }
                let key_result =
                    Self::internal_SerializeObjectKey_0_Tagged_String__bool_DisallowGarbageCollection_r_2341c(
                        this, key_name, comma, no_gc,
                    );
                if key_result != fast_json_stringifier_object_key_result::kSuccess {
                    DescriptorArray::set_fast_iterable(
                        descriptors.op_arrow(),
                        descriptor_array_fast_iterable_state::kJsonSlow,
                    );
                    if key_result == fast_json_stringifier_object_key_result::kSlowPath {
                        return SLOW_PATH;
                    }
                }
                // TrySerializeSimpleObject won't trigger GCs. See DisableGCMole scopes in
                // SerializeJSPrimitiveWrapper for explanation.
                let result = Self::internal_TrySerializeSimpleObject_Tagged_JSAny_478df(this, property);
                match result {
                    SUCCESS => {
                        comma = true;
                    }
                    UNDEFINED => {}
                    JS_OBJECT | JS_ARRAY => {
                        SmallVector_ContinuationRecord_16::push_back(
                            &raw mut (*this).stack_,
                            ContinuationRecord::ForJSObjectResume::<1>(
                                internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_T_674_97d97::<JSObject>(
                                    obj,
                                ),
                                descriptor_idx.wrapping_add(1),
                                nof_descriptors,
                                in_object_properties,
                                in_object_properties_start,
                                descriptors,
                            ),
                        );
                        SmallVector_ContinuationRecord_16::push_back(
                            &raw mut (*this).stack_,
                            ContinuationRecord::ForJSAny(property, result),
                        );
                        return result;
                    }
                    CHANGE_ENCODING => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    SLOW_PATH | EXCEPTION => return result,
                    _ => {}
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::internal_AppendCharacter_i8_i8_2278_227ce(this, b'}' as i8);
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn internal_ResumeJSObject_3_Tagged_JSObject_u16_u16_u8_u8_Tagged_Descriptor_e3286(
        this: *mut Self,
        obj: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
        start_descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: internal_Tagged_c3d49<DescriptorArray, Tagged_HeapObject>,
        mut comma: bool,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierResult {
        let mut range = InternalIndex_Range::new_usize(start_descriptor_idx as usize, nof_descriptors as usize);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range);
        let end_1 = InternalIndex_Range::end(&raw mut range);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                // We don't deal with dictionary mode objects on the fast-path, so the index
                // is guaranteed to be less than uint16_t::max.
                let descriptor_idx = i.as_uint32() as u16;
                let name = DescriptorArray::GetKey(descriptors.op_arrow(), i);
                if IsSymbol_Tagged_HeapObject(name.base) {
                    DescriptorArray::set_fast_iterable(
                        descriptors.op_arrow(),
                        descriptor_array_fast_iterable_state::kJsonSlow,
                    );
                    break 'next;
                }
                let details = DescriptorArray::GetDetails(descriptors.op_arrow(), i);
                if details.IsDontEnum() {
                    DescriptorArray::set_fast_iterable(
                        descriptors.op_arrow(),
                        descriptor_array_fast_iterable_state::kJsonSlow,
                    );
                    break 'next;
                }
                if details.location() != property_location::kField {
                    DescriptorArray::set_fast_iterable(
                        descriptors.op_arrow(),
                        descriptor_array_fast_iterable_state::kJsonSlow,
                    );
                    return SLOW_PATH;
                }
                // Load the property using the offset stored in the property details.
                let mut storage = obj.base;
                if !details.is_in_object() {
                    storage = JSReceiver::property_array(obj.op_arrow() as *const JSReceiver).base;
                }
                let offset = (details.field_offset() as i32).wrapping_mul(kTaggedSize);
                let property = TaggedField_JSAny::internal_Relaxed_Load_Tagged_HeapObject_i32_a9f93(storage, offset);
                let key_name =
                    internal_Cast_T_SourceLocation_520_d1ea1::<Name, String_>(name, SourceLocation::CurrentIfDebug());
                if IsUndefined(property.base) || IsSymbol(property.base) {
                    // Even if we don't serialize the key, check if it is fast iterable to
                    // avoid false positives in DescriptorArray::fast_iterable.
                    if !IsFastKey(key_name, no_gc) {
                        DescriptorArray::set_fast_iterable(
                            descriptors.op_arrow(),
                            descriptor_array_fast_iterable_state::kJsonSlow,
                        );
                    }
                    break 'next;
                }
                let key_result =
                    Self::internal_SerializeObjectKey_0_Tagged_String__bool_DisallowGarbageCollection_r_2341c(
                        this, key_name, comma, no_gc,
                    );
                if key_result != fast_json_stringifier_object_key_result::kSuccess {
                    DescriptorArray::set_fast_iterable(
                        descriptors.op_arrow(),
                        descriptor_array_fast_iterable_state::kJsonSlow,
                    );
                    if key_result == fast_json_stringifier_object_key_result::kSlowPath {
                        return SLOW_PATH;
                    }
                }
                // TrySerializeSimpleObject won't trigger GCs. See DisableGCMole scopes in
                // SerializeJSPrimitiveWrapper for explanation.
                let result = Self::internal_TrySerializeSimpleObject_Tagged_JSAny_478df(this, property);
                match result {
                    SUCCESS => {
                        comma = true;
                    }
                    UNDEFINED => {}
                    JS_OBJECT | JS_ARRAY => {
                        SmallVector_ContinuationRecord_16::push_back(
                            &raw mut (*this).stack_,
                            ContinuationRecord::ForJSObjectResume::<3>(
                                internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_T_674_97d97::<JSObject>(
                                    obj,
                                ),
                                descriptor_idx.wrapping_add(1),
                                nof_descriptors,
                                in_object_properties,
                                in_object_properties_start,
                                descriptors,
                            ),
                        );
                        SmallVector_ContinuationRecord_16::push_back(
                            &raw mut (*this).stack_,
                            ContinuationRecord::ForJSAny(property, result),
                        );
                        return result;
                    }
                    CHANGE_ENCODING => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    SLOW_PATH | EXCEPTION => return result,
                    _ => {}
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::internal_AppendCharacter_i8_i8_2278_227ce(this, b'}' as i8);
        if nof_descriptors as i32 == DescriptorArray::number_of_descriptors(descriptors.op_arrow()) as i32 {
            DescriptorArray::set_fast_iterable_if(
                descriptors.op_arrow(),
                descriptor_array_fast_iterable_state::kJsonFast,
                descriptor_array_fast_iterable_state::kUnknown,
            );
        }
        SUCCESS
    }

    pub unsafe fn internal_SerializeJSArray_Tagged_JSArray_3cd91(
        this: *mut Self,
        array: internal_Tagged_c3d49<JSArray, Tagged_HeapObject>,
    ) -> FastJsonStringifierResult {
        if !CanFastSerializeJSArrayFastPath(array, (*this).initial_jsarray_proto_, (*this).isolate_) {
            return SLOW_PATH;
        }
        Self::internal_AppendCharacter_i8_i8_2278_227ce(this, b'[' as i8);
        let length: u32 = rt::f64_to_u32(Object::NumberValue_Tagged_Number(JSArray::length(array.op_arrow())));
        let elements = JSObject::elements(array.op_arrow() as *const JSObject);
        match JSObject::GetElementsKind(array.op_arrow() as *const JSObject) {
            PACKED_SMI_ELEMENTS => {
                if length > kArrayInterruptLength {
                    Self::internal_SerializeFixedArrayWithInterruptCheck_0_Tagged_FixedArrayBase_u32_u32_3039_a7915(
                        this, elements, 0, length,
                    )
                } else {
                    Self::internal_SerializeFixedArray_0_Tagged_FixedArrayBase_u32_u32_3083_b7f7b(
                        this, elements, 0, length,
                    )
                }
            }
            PACKED_ELEMENTS => {
                if length > kArrayInterruptLength {
                    Self::internal_SerializeFixedArrayWithInterruptCheck_2_Tagged_FixedArrayBase_u32_u32_3039_152a4(
                        this, elements, 0, length,
                    )
                } else {
                    Self::internal_SerializeFixedArray_2_Tagged_FixedArrayBase_u32_u32_3083_d3cc3(
                        this, elements, 0, length,
                    )
                }
            }
            PACKED_DOUBLE_ELEMENTS => {
                if length > kArrayInterruptLength {
                    Self::internal_SerializeFixedArrayWithInterruptCheck_4_Tagged_FixedArrayBase_u32_u32_3039_f67f9(
                        this, elements, 0, length,
                    )
                } else {
                    Self::internal_SerializeFixedArray_4_Tagged_FixedArrayBase_u32_u32_3083_cb8d2(
                        this, elements, 0, length,
                    )
                }
            }
            HOLEY_SMI_ELEMENTS => {
                if !Protectors::IsNoElementsIntact((*this).isolate_) {
                    return SLOW_PATH;
                }
                if length > kArrayInterruptLength {
                    Self::internal_SerializeFixedArrayWithInterruptCheck_1_Tagged_FixedArrayBase_u32_u32_3039_48d86(
                        this, elements, 0, length,
                    )
                } else {
                    Self::internal_SerializeFixedArray_1_Tagged_FixedArrayBase_u32_u32_3083_543af(
                        this, elements, 0, length,
                    )
                }
            }
            HOLEY_ELEMENTS => {
                if !Protectors::IsNoElementsIntact((*this).isolate_) {
                    return SLOW_PATH;
                }
                if length > kArrayInterruptLength {
                    Self::internal_SerializeFixedArrayWithInterruptCheck_3_Tagged_FixedArrayBase_u32_u32_3039_f1bcc(
                        this, elements, 0, length,
                    )
                } else {
                    Self::internal_SerializeFixedArray_3_Tagged_FixedArrayBase_u32_u32_3083_406ae(
                        this, elements, 0, length,
                    )
                }
            }
            HOLEY_DOUBLE_ELEMENTS => {
                if !Protectors::IsNoElementsIntact((*this).isolate_) {
                    return SLOW_PATH;
                }
                if length > kArrayInterruptLength {
                    Self::internal_SerializeFixedArrayWithInterruptCheck_5_Tagged_FixedArrayBase_u32_u32_3039_3432e(
                        this, elements, 0, length,
                    )
                } else {
                    Self::internal_SerializeFixedArray_5_Tagged_FixedArrayBase_u32_u32_3083_e6bdb(
                        this, elements, 0, length,
                    )
                }
            }
            _ => SLOW_PATH,
        }
    }

    pub unsafe fn internal_SerializeFixedArrayWithInterruptCheck_5_Tagged_FixedArrayBase_u32_u32_3039_3432e(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        start_index: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate_);
        let mut limit = length.min(start_index.wrapping_add(kArrayInterruptLength));
        // GCMole doesn't handle kNoGC interrupts correctly.
        let mut i = start_index;
        loop {
            while i < limit {
                let result = Self::internal_SerializeFixedArrayElement_Tagged_FixedDoubleArray_u32_u32_3099_47e69(
                    this,
                    internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedDoubleArray>(
                        elements,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    i,
                    length,
                );
                if result != SUCCESS {
                    return result;
                }
                i = i.wrapping_add(1);
            }
            if i >= length {
                Self::internal_AppendCharacter_i8_i8_2278_227ce(this, b']' as i8);
                return SUCCESS;
            }
            limit = length.min(limit.wrapping_add(kArrayInterruptLength));
            // A TerminationException can actually trigger a GC when allocating the
            // message object. We don't touch any of the heap objects after we
            // encountered an exception, so this is fine.
            if StackLimitCheck::InterruptRequested(&raw mut interrupt_check, stack_guard_interrupt_level::kAnyEffect)
                && IsExceptionHole(StackGuard::HandleInterrupts(
                    Isolate::stack_guard((*this).isolate_),
                    stack_guard_interrupt_level::kNoGC,
                ))
            {
                return EXCEPTION;
            }
        }
    }

    pub unsafe fn internal_SerializeFixedArrayWithInterruptCheck_3_Tagged_FixedArrayBase_u32_u32_3039_f1bcc(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        start_index: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate_);
        let mut limit = length.min(start_index.wrapping_add(kArrayInterruptLength));
        // GCMole doesn't handle kNoGC interrupts correctly.
        let mut i = start_index;
        loop {
            while i < limit {
                let result =
                    Self::internal_SerializeFixedArrayElement_3_1_FixedArray_Tagged_FixedArray_u32_u32_3099_f8fe4(
                        this,
                        internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                            elements,
                            SourceLocation::CurrentIfDebug(),
                        ),
                        i,
                        length,
                    );
                if result != SUCCESS {
                    return result;
                }
                i = i.wrapping_add(1);
            }
            if i >= length {
                Self::internal_AppendCharacter_i8_i8_2278_227ce(this, b']' as i8);
                return SUCCESS;
            }
            limit = length.min(limit.wrapping_add(kArrayInterruptLength));
            // A TerminationException can actually trigger a GC when allocating the
            // message object. We don't touch any of the heap objects after we
            // encountered an exception, so this is fine.
            if StackLimitCheck::InterruptRequested(&raw mut interrupt_check, stack_guard_interrupt_level::kAnyEffect)
                && IsExceptionHole(StackGuard::HandleInterrupts(
                    Isolate::stack_guard((*this).isolate_),
                    stack_guard_interrupt_level::kNoGC,
                ))
            {
                return EXCEPTION;
            }
        }
    }

    pub unsafe fn internal_SerializeFixedArrayWithInterruptCheck_1_Tagged_FixedArrayBase_u32_u32_3039_48d86(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        start_index: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate_);
        let mut limit = length.min(start_index.wrapping_add(kArrayInterruptLength));
        // GCMole doesn't handle kNoGC interrupts correctly.
        let mut i = start_index;
        loop {
            while i < limit {
                let result = Self::internal_SerializeFixedArrayElement_Tagged_FixedArray_u32_u32_3099_8caaf(
                    this,
                    internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                        elements,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    i,
                    length,
                );
                if result != SUCCESS {
                    return result;
                }
                i = i.wrapping_add(1);
            }
            if i >= length {
                Self::internal_AppendCharacter_i8_i8_2278_227ce(this, b']' as i8);
                return SUCCESS;
            }
            limit = length.min(limit.wrapping_add(kArrayInterruptLength));
            // A TerminationException can actually trigger a GC when allocating the
            // message object. We don't touch any of the heap objects after we
            // encountered an exception, so this is fine.
            if StackLimitCheck::InterruptRequested(&raw mut interrupt_check, stack_guard_interrupt_level::kAnyEffect)
                && IsExceptionHole(StackGuard::HandleInterrupts(
                    Isolate::stack_guard((*this).isolate_),
                    stack_guard_interrupt_level::kNoGC,
                ))
            {
                return EXCEPTION;
            }
        }
    }

    pub unsafe fn internal_SerializeFixedArrayWithInterruptCheck_4_Tagged_FixedArrayBase_u32_u32_3039_f67f9(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        start_index: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate_);
        let mut limit = length.min(start_index.wrapping_add(kArrayInterruptLength));
        // GCMole doesn't handle kNoGC interrupts correctly.
        let mut i = start_index;
        loop {
            while i < limit {
                let result = Self::internal_SerializeFixedArrayElement_Tagged_FixedDoubleArray_u32_u32_3099_c7bc1(
                    this,
                    internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedDoubleArray>(
                        elements,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    i,
                    length,
                );
                if result != SUCCESS {
                    return result;
                }
                i = i.wrapping_add(1);
            }
            if i >= length {
                Self::internal_AppendCharacter_i8_i8_2278_227ce(this, b']' as i8);
                return SUCCESS;
            }
            limit = length.min(limit.wrapping_add(kArrayInterruptLength));
            // A TerminationException can actually trigger a GC when allocating the
            // message object. We don't touch any of the heap objects after we
            // encountered an exception, so this is fine.
            if StackLimitCheck::InterruptRequested(&raw mut interrupt_check, stack_guard_interrupt_level::kAnyEffect)
                && IsExceptionHole(StackGuard::HandleInterrupts(
                    Isolate::stack_guard((*this).isolate_),
                    stack_guard_interrupt_level::kNoGC,
                ))
            {
                return EXCEPTION;
            }
        }
    }

    pub unsafe fn internal_SerializeFixedArrayWithInterruptCheck_2_Tagged_FixedArrayBase_u32_u32_3039_152a4(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        start_index: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate_);
        let mut limit = length.min(start_index.wrapping_add(kArrayInterruptLength));
        // GCMole doesn't handle kNoGC interrupts correctly.
        let mut i = start_index;
        loop {
            while i < limit {
                let result =
                    Self::internal_SerializeFixedArrayElement_2_1_FixedArray_Tagged_FixedArray_u32_u32_3099_478c4(
                        this,
                        internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                            elements,
                            SourceLocation::CurrentIfDebug(),
                        ),
                        i,
                        length,
                    );
                if result != SUCCESS {
                    return result;
                }
                i = i.wrapping_add(1);
            }
            if i >= length {
                Self::internal_AppendCharacter_i8_i8_2278_227ce(this, b']' as i8);
                return SUCCESS;
            }
            limit = length.min(limit.wrapping_add(kArrayInterruptLength));
            // A TerminationException can actually trigger a GC when allocating the
            // message object. We don't touch any of the heap objects after we
            // encountered an exception, so this is fine.
            if StackLimitCheck::InterruptRequested(&raw mut interrupt_check, stack_guard_interrupt_level::kAnyEffect)
                && IsExceptionHole(StackGuard::HandleInterrupts(
                    Isolate::stack_guard((*this).isolate_),
                    stack_guard_interrupt_level::kNoGC,
                ))
            {
                return EXCEPTION;
            }
        }
    }

    pub unsafe fn internal_SerializeFixedArrayWithInterruptCheck_0_Tagged_FixedArrayBase_u32_u32_3039_a7915(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        start_index: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate_);
        let mut limit = length.min(start_index.wrapping_add(kArrayInterruptLength));
        // GCMole doesn't handle kNoGC interrupts correctly.
        let mut i = start_index;
        loop {
            while i < limit {
                let result = Self::internal_SerializeFixedArrayElement_Tagged_FixedArray_u32_u32_3099_94125(
                    this,
                    internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                        elements,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    i,
                    length,
                );
                if result != SUCCESS {
                    return result;
                }
                i = i.wrapping_add(1);
            }
            if i >= length {
                Self::internal_AppendCharacter_i8_i8_2278_227ce(this, b']' as i8);
                return SUCCESS;
            }
            limit = length.min(limit.wrapping_add(kArrayInterruptLength));
            // A TerminationException can actually trigger a GC when allocating the
            // message object. We don't touch any of the heap objects after we
            // encountered an exception, so this is fine.
            if StackLimitCheck::InterruptRequested(&raw mut interrupt_check, stack_guard_interrupt_level::kAnyEffect)
                && IsExceptionHole(StackGuard::HandleInterrupts(
                    Isolate::stack_guard((*this).isolate_),
                    stack_guard_interrupt_level::kNoGC,
                ))
            {
                return EXCEPTION;
            }
        }
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArray_5_Tagged_FixedArrayBase_u32_u32_3083_e6bdb(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        start_index: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        for i in start_index..length {
            let result = Self::internal_SerializeFixedArrayElement_Tagged_FixedDoubleArray_u32_u32_3099_47e69(
                this,
                internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedDoubleArray>(
                    elements,
                    SourceLocation::CurrentIfDebug(),
                ),
                i,
                length,
            );
            if result != SUCCESS {
                return result;
            }
        }
        Self::internal_AppendCharacter_i8_i8_2278_227ce(this, b']' as i8);
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArray_3_Tagged_FixedArrayBase_u32_u32_3083_406ae(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        start_index: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        for i in start_index..length {
            let result = Self::internal_SerializeFixedArrayElement_3_0_FixedArray_Tagged_FixedArray_u32_u32_3099_9710e(
                this,
                internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                    elements,
                    SourceLocation::CurrentIfDebug(),
                ),
                i,
                length,
            );
            if result != SUCCESS {
                return result;
            }
        }
        Self::internal_AppendCharacter_i8_i8_2278_227ce(this, b']' as i8);
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArray_1_Tagged_FixedArrayBase_u32_u32_3083_543af(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        start_index: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        for i in start_index..length {
            let result = Self::internal_SerializeFixedArrayElement_Tagged_FixedArray_u32_u32_3099_8caaf(
                this,
                internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                    elements,
                    SourceLocation::CurrentIfDebug(),
                ),
                i,
                length,
            );
            if result != SUCCESS {
                return result;
            }
        }
        Self::internal_AppendCharacter_i8_i8_2278_227ce(this, b']' as i8);
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArray_4_Tagged_FixedArrayBase_u32_u32_3083_cb8d2(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        start_index: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        for i in start_index..length {
            let result = Self::internal_SerializeFixedArrayElement_Tagged_FixedDoubleArray_u32_u32_3099_c7bc1(
                this,
                internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedDoubleArray>(
                    elements,
                    SourceLocation::CurrentIfDebug(),
                ),
                i,
                length,
            );
            if result != SUCCESS {
                return result;
            }
        }
        Self::internal_AppendCharacter_i8_i8_2278_227ce(this, b']' as i8);
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArray_2_Tagged_FixedArrayBase_u32_u32_3083_d3cc3(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        start_index: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        for i in start_index..length {
            let result = Self::internal_SerializeFixedArrayElement_2_0_FixedArray_Tagged_FixedArray_u32_u32_3099_e7445(
                this,
                internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                    elements,
                    SourceLocation::CurrentIfDebug(),
                ),
                i,
                length,
            );
            if result != SUCCESS {
                return result;
            }
        }
        Self::internal_AppendCharacter_i8_i8_2278_227ce(this, b']' as i8);
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArray_0_Tagged_FixedArrayBase_u32_u32_3083_b7f7b(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        start_index: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        for i in start_index..length {
            let result = Self::internal_SerializeFixedArrayElement_Tagged_FixedArray_u32_u32_3099_94125(
                this,
                internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                    elements,
                    SourceLocation::CurrentIfDebug(),
                ),
                i,
                length,
            );
            if result != SUCCESS {
                return result;
            }
        }
        Self::internal_AppendCharacter_i8_i8_2278_227ce(this, b']' as i8);
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArrayElement_3_0_FixedArray_Tagged_FixedArray_u32_u32_3099_9710e(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        if FixedArray::is_the_hole(elements.op_arrow(), (*this).isolate_, i) {
            // "null" + optional comma
            if !Self::EnsureCapacity(this, 5) {
                return SLOW_PATH;
            }
            Self::internal_SeparatorUnchecked_bool_09edd(this, i > 0);
            Self::internal_AppendCStringLiteralUnchecked_i8_array_ref_2285_fb7a7::<5>(
                this,
                c"null".as_ptr() as *const [i8; 5],
            );
            return SUCCESS;
        }
        Self::internal_Separator_bool_aa642(this, i > 0);
        let obj = internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<JSAny>(
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                elements.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        // TrySerializeSimpleObject won't trigger GCs. See DisableGCMole scopes in
        // SerializeJSPrimitiveWrapper for explanation.
        let result = Self::internal_TrySerializeSimpleObject_Tagged_JSAny_478df(this, obj);
        match result {
            UNDEFINED => {
                Self::internal_AppendCStringLiteral_i8_array_ref_2294_4a6a1::<5>(
                    this,
                    c"null".as_ptr() as *const [i8; 5],
                );
                return SUCCESS;
            }
            CHANGE_ENCODING => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            JS_OBJECT | JS_ARRAY => {
                SmallVector_ContinuationRecord_16::push_back(
                    &raw mut (*this).stack_,
                    ContinuationRecord::ForJSArrayResume::<{ ContinuationRecord::kArrayResume_Holey }>(
                        internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_2b277::<
                            FixedArray,
                        >(elements),
                        i.wrapping_add(1),
                        length,
                    ),
                );
                if result == JS_OBJECT {
                    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
                    let obj_result =
                        Self::internal_SerializeJSObject_Tagged_JSObject_DisallowGarbageCollection_ref_53f43(
                            this,
                            internal_Cast_T_SourceLocation_520_7b03b::<JSAny, JSObject>(
                                obj,
                                SourceLocation::CurrentIfDebug(),
                            ),
                            &raw const no_gc,
                        );
                    if obj_result == SUCCESS {
                        SmallVector_ContinuationRecord_16::base_pop_back_usize_7af63(&raw mut (*this).stack_, 1);
                    }
                    return obj_result;
                }
                SmallVector_ContinuationRecord_16::push_back(
                    &raw mut (*this).stack_,
                    ContinuationRecord::ForJSAny(obj, result),
                );
                return result;
            }
            SUCCESS | SLOW_PATH | EXCEPTION => return result,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArrayElement_3_1_FixedArray_Tagged_FixedArray_u32_u32_3099_f8fe4(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        if FixedArray::is_the_hole(elements.op_arrow(), (*this).isolate_, i) {
            // "null" + optional comma
            if !Self::EnsureCapacity(this, 5) {
                return SLOW_PATH;
            }
            Self::internal_SeparatorUnchecked_bool_09edd(this, i > 0);
            Self::internal_AppendCStringLiteralUnchecked_i8_array_ref_2285_fb7a7::<5>(
                this,
                c"null".as_ptr() as *const [i8; 5],
            );
            return SUCCESS;
        }
        Self::internal_Separator_bool_aa642(this, i > 0);
        let obj = internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<JSAny>(
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                elements.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        // TrySerializeSimpleObject won't trigger GCs. See DisableGCMole scopes in
        // SerializeJSPrimitiveWrapper for explanation.
        let result = Self::internal_TrySerializeSimpleObject_Tagged_JSAny_478df(this, obj);
        match result {
            UNDEFINED => {
                Self::internal_AppendCStringLiteral_i8_array_ref_2294_4a6a1::<5>(
                    this,
                    c"null".as_ptr() as *const [i8; 5],
                );
                return SUCCESS;
            }
            CHANGE_ENCODING => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            JS_OBJECT | JS_ARRAY => {
                SmallVector_ContinuationRecord_16::push_back(
                    &raw mut (*this).stack_,
                    ContinuationRecord::ForJSArrayResume::<{ ContinuationRecord::kArrayResume_Holey_WithInterrupts }>(
                        internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_2b277::<
                            FixedArray,
                        >(elements),
                        i.wrapping_add(1),
                        length,
                    ),
                );
                SmallVector_ContinuationRecord_16::push_back(
                    &raw mut (*this).stack_,
                    ContinuationRecord::ForJSAny(obj, result),
                );
                return result;
            }
            SUCCESS | SLOW_PATH | EXCEPTION => return result,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArrayElement_2_0_FixedArray_Tagged_FixedArray_u32_u32_3099_e7445(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        Self::internal_Separator_bool_aa642(this, i > 0);
        let obj = internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<JSAny>(
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                elements.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        // TrySerializeSimpleObject won't trigger GCs. See DisableGCMole scopes in
        // SerializeJSPrimitiveWrapper for explanation.
        let result = Self::internal_TrySerializeSimpleObject_Tagged_JSAny_478df(this, obj);
        match result {
            UNDEFINED => {
                Self::internal_AppendCStringLiteral_i8_array_ref_2294_4a6a1::<5>(
                    this,
                    c"null".as_ptr() as *const [i8; 5],
                );
                return SUCCESS;
            }
            CHANGE_ENCODING => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            JS_OBJECT | JS_ARRAY => {
                SmallVector_ContinuationRecord_16::push_back(
                    &raw mut (*this).stack_,
                    ContinuationRecord::ForJSArrayResume::<{ ContinuationRecord::kArrayResume }>(
                        internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_2b277::<
                            FixedArray,
                        >(elements),
                        i.wrapping_add(1),
                        length,
                    ),
                );
                if result == JS_OBJECT {
                    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
                    let obj_result =
                        Self::internal_SerializeJSObject_Tagged_JSObject_DisallowGarbageCollection_ref_53f43(
                            this,
                            internal_Cast_T_SourceLocation_520_7b03b::<JSAny, JSObject>(
                                obj,
                                SourceLocation::CurrentIfDebug(),
                            ),
                            &raw const no_gc,
                        );
                    if obj_result == SUCCESS {
                        SmallVector_ContinuationRecord_16::base_pop_back_usize_7af63(&raw mut (*this).stack_, 1);
                    }
                    return obj_result;
                }
                SmallVector_ContinuationRecord_16::push_back(
                    &raw mut (*this).stack_,
                    ContinuationRecord::ForJSAny(obj, result),
                );
                return result;
            }
            SUCCESS | SLOW_PATH | EXCEPTION => return result,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArrayElement_2_1_FixedArray_Tagged_FixedArray_u32_u32_3099_478c4(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        Self::internal_Separator_bool_aa642(this, i > 0);
        let obj = internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<JSAny>(
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                elements.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        // TrySerializeSimpleObject won't trigger GCs. See DisableGCMole scopes in
        // SerializeJSPrimitiveWrapper for explanation.
        let result = Self::internal_TrySerializeSimpleObject_Tagged_JSAny_478df(this, obj);
        match result {
            UNDEFINED => {
                Self::internal_AppendCStringLiteral_i8_array_ref_2294_4a6a1::<5>(
                    this,
                    c"null".as_ptr() as *const [i8; 5],
                );
                return SUCCESS;
            }
            CHANGE_ENCODING => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            JS_OBJECT | JS_ARRAY => {
                SmallVector_ContinuationRecord_16::push_back(
                    &raw mut (*this).stack_,
                    ContinuationRecord::ForJSArrayResume::<{ ContinuationRecord::kArrayResume_WithInterrupts }>(
                        internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_2b277::<
                            FixedArray,
                        >(elements),
                        i.wrapping_add(1),
                        length,
                    ),
                );
                SmallVector_ContinuationRecord_16::push_back(
                    &raw mut (*this).stack_,
                    ContinuationRecord::ForJSAny(obj, result),
                );
                return result;
            }
            SUCCESS | SLOW_PATH | EXCEPTION => return result,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(never)]
    pub unsafe fn ResumeFrom_u8(
        this: *mut Self,
        old_stringifier: *mut FastJsonStringifier<u8>,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierResult {
        (*this).initial_jsobject_proto_ = (*old_stringifier).initial_jsobject_proto_;
        (*this).initial_jsarray_proto_ = (*old_stringifier).initial_jsarray_proto_;
        SmallVector_ContinuationRecord_16::base_op_assign_T_c2471(
            &raw mut (*this).stack_,
            &raw const (*old_stringifier).stack_,
        );
        let mut cont = *SmallVector_ContinuationRecord_16::back(&raw mut (*this).stack_);
        SmallVector_ContinuationRecord_16::base_pop_back_usize_7af63(&raw mut (*this).stack_, 1);
        if ContinuationRecord::type_(&raw const cont) == ContinuationRecord::kObjectKey {
            // Serializing an object key caused an encoding change.
            let key_result = Self::internal_SerializeObjectKey_0_Tagged_String__bool_DisallowGarbageCollection_r_2341c(
                this,
                ContinuationRecord::object_key(&raw const cont),
                ContinuationRecord::object_key_comma(&raw const cont),
                no_gc,
            );
            if key_result == fast_json_stringifier_object_key_result::kSlowPath {
                return SLOW_PATH;
            }
            // Resuming due to encoding change of an object key guarantees that there
            // are at least two other objects on the stack (the value for that key, and
            // the continuation record for the object the key is a member of).
            cont = *SmallVector_ContinuationRecord_16::back(&raw mut (*this).stack_);
            SmallVector_ContinuationRecord_16::base_pop_back_usize_7af63(&raw mut (*this).stack_, 1);
            // Check that we have the object's continuation record.
        }
        if ContinuationRecord::type_(&raw const cont) == ContinuationRecord::kSimpleObject {
            // TrySerializeSimpleObject won't trigger GCs. See DisableGCMole scopes in
            // SerializeJSPrimitiveWrapper for explanation.
            let result = Self::internal_TrySerializeSimpleObject_Tagged_JSAny_478df(
                this,
                ContinuationRecord::simple_object(&raw const cont),
            );
            if result != SUCCESS {
                return result;
            }
            // Early return if a top-level string triggered the encoding change.
            if SmallVector_ContinuationRecord_16::empty(&raw const (*this).stack_) {
                return result;
            }
            cont = *SmallVector_ContinuationRecord_16::back(&raw mut (*this).stack_);
            SmallVector_ContinuationRecord_16::base_pop_back_usize_7af63(&raw mut (*this).stack_, 1);
        }
        Self::internal_SerializeObject_ContinuationRecord_DisallowGarbageCollection_re_558ef(this, cont, no_gc)
    }

    pub unsafe fn internal_SerializeObject_ContinuationRecord_DisallowGarbageCollection_re_558ef(
        this: *mut Self,
        mut cont: ContinuationRecord,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierResult {
        // GCMole doesn't handle kNoGC interrupts correctly.
        let mut interrupt_budget = kGlobalInterruptBudget;
        let mut result: FastJsonStringifierResult = 0;
        loop {
            interrupt_budget = interrupt_budget.wrapping_sub(1);
            if interrupt_budget == 0 {
                result = Self::HandleInterruptAndCheckCycle(this);
                if result != SUCCESS {
                    return result;
                }
                interrupt_budget = kGlobalInterruptBudget;
            }
            match ContinuationRecord::type_(&raw const cont) {
                ContinuationRecord::kObject => {
                    result = Self::internal_SerializeJSObject_Tagged_JSObject_DisallowGarbageCollection_ref_53f43(
                        this,
                        ContinuationRecord::js_object(&raw const cont),
                        no_gc,
                    );
                }
                ContinuationRecord::kObjectResume_Uninitialized => {
                    result = Self::internal_ResumeJSObject_3_Tagged_JSObject_u16_u16_u8_u8_Tagged_Descriptor_e3286(
                        this,
                        ContinuationRecord::js_object(&raw const cont),
                        ContinuationRecord::object_descriptor_idx(&raw const cont),
                        ContinuationRecord::object_nof_descriptors(&raw const cont),
                        ContinuationRecord::object_in_object_properties(&raw const cont),
                        ContinuationRecord::object_in_object_properties_start(&raw const cont),
                        ContinuationRecord::object_descriptors(&raw const cont),
                        true,
                        no_gc,
                    );
                }
                ContinuationRecord::kObjectResume_FastIterable => {
                    result = Self::internal_ResumeJSObject_0_Tagged_JSObject_u16_u16_u8_u8_Tagged_Descriptor_9732e(
                        this,
                        ContinuationRecord::js_object(&raw const cont),
                        ContinuationRecord::object_descriptor_idx(&raw const cont),
                        ContinuationRecord::object_nof_descriptors(&raw const cont),
                        ContinuationRecord::object_in_object_properties(&raw const cont),
                        ContinuationRecord::object_in_object_properties_start(&raw const cont),
                        ContinuationRecord::object_descriptors(&raw const cont),
                        true,
                        no_gc,
                    );
                }
                ContinuationRecord::kObjectResume_SlowIterable => {
                    result = Self::internal_ResumeJSObject_1_Tagged_JSObject_u16_u16_u8_u8_Tagged_Descriptor_0c635(
                        this,
                        ContinuationRecord::js_object(&raw const cont),
                        ContinuationRecord::object_descriptor_idx(&raw const cont),
                        ContinuationRecord::object_nof_descriptors(&raw const cont),
                        ContinuationRecord::object_in_object_properties(&raw const cont),
                        ContinuationRecord::object_in_object_properties_start(&raw const cont),
                        ContinuationRecord::object_descriptors(&raw const cont),
                        true,
                        no_gc,
                    );
                }
                ContinuationRecord::kArray => {
                    result = Self::internal_SerializeJSArray_Tagged_JSArray_3cd91(
                        this,
                        ContinuationRecord::js_array(&raw const cont),
                    );
                }
                ContinuationRecord::kArrayResume => {
                    result = Self::internal_SerializeFixedArray_2_Tagged_FixedArrayBase_u32_u32_3083_d3cc3(
                        this,
                        ContinuationRecord::array_elements(&raw const cont),
                        ContinuationRecord::array_index(&raw const cont),
                        ContinuationRecord::array_length(&raw const cont),
                    );
                }
                ContinuationRecord::kArrayResume_Holey => {
                    result = Self::internal_SerializeFixedArray_3_Tagged_FixedArrayBase_u32_u32_3083_406ae(
                        this,
                        ContinuationRecord::array_elements(&raw const cont),
                        ContinuationRecord::array_index(&raw const cont),
                        ContinuationRecord::array_length(&raw const cont),
                    );
                }
                ContinuationRecord::kArrayResume_WithInterrupts => {
                    result =
                        Self::internal_SerializeFixedArrayWithInterruptCheck_2_Tagged_FixedArrayBase_u32_u32_3039_152a4(
                            this,
                            ContinuationRecord::array_elements(&raw const cont),
                            ContinuationRecord::array_index(&raw const cont),
                            ContinuationRecord::array_length(&raw const cont),
                        );
                }
                ContinuationRecord::kArrayResume_Holey_WithInterrupts => {
                    result =
                        Self::internal_SerializeFixedArrayWithInterruptCheck_3_Tagged_FixedArrayBase_u32_u32_3039_f1bcc(
                            this,
                            ContinuationRecord::array_elements(&raw const cont),
                            ContinuationRecord::array_index(&raw const cont),
                            ContinuationRecord::array_length(&raw const cont),
                        );
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
            if result as i32 > JS_ARRAY as i32 {
                return result;
            }
            if SmallVector_ContinuationRecord_16::empty(&raw const (*this).stack_) {
                return SUCCESS;
            }
            cont = *SmallVector_ContinuationRecord_16::back(&raw mut (*this).stack_);
            SmallVector_ContinuationRecord_16::base_pop_back_usize_7af63(&raw mut (*this).stack_, 1);
        }
    }

    #[inline(always)]
    pub unsafe fn internal_AppendString_u8_u8_ptr_usize_DisallowGarbageCollection_ref_3407_7c293(
        this: *mut Self,
        chars: *const u8,
        length: usize,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        let kUseSimdLengthThreshold = (32 / size_of::<u8>()) as i32;
        if length >= kUseSimdLengthThreshold as usize {
            return Self::internal_AppendStringSIMD_u8_u8_ptr_usize_DisallowGarbageCollection_ref_3523_a9120(
                this, chars, length, no_gc,
            );
        }
        Self::internal_AppendStringSWAR_u8_u8_ptr_usize_usize_usize_DisallowGarbageCollect_e8099(
            this, chars, length, 0, 0, no_gc,
        )
    }

    #[inline(always)]
    pub unsafe fn AppendString_u16(
        this: *mut Self,
        chars: *const u16,
        length: usize,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        let kUseSimdLengthThreshold = (32 / size_of::<u16>()) as i32;
        if length >= kUseSimdLengthThreshold as usize {
            return Self::AppendStringSIMD_u16(this, chars, length, no_gc);
        }
        Self::AppendStringSWAR_u16(this, chars, length, 0, 0, no_gc)
    }

    #[inline(always)]
    pub unsafe fn internal_AppendStringNoEscapes_u8_u8_ptr_usize_DisallowGarbageCollection_ref_3419_d78a2(
        this: *mut Self,
        chars: *const u8,
        length: usize,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        OutBuffer::<u16>::internal_Append_u8_u8_ptr_usize_1861_b745c(&raw mut (*this).buffer_, chars, length);
    }

    #[inline(always)]
    pub unsafe fn AppendStringNoEscapes_u16(
        this: *mut Self,
        chars: *const u16,
        length: usize,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        OutBuffer::<u16>::Append_u16(&raw mut (*this).buffer_, chars, length);
    }

    #[inline(always)]
    pub unsafe fn internal_AppendEscapedChar_u8_u8_ptr_usize_usize_usize_3427_1272a(
        this: *mut Self,
        chars: *const u8,
        length: usize,
        i: usize,
        uncopied_src_index: usize,
    ) -> usize {
        let c = *chars.add(i);
        OutBuffer::<u16>::internal_Append_u8_u8_ptr_usize_1861_b745c(
            &raw mut (*this).buffer_,
            chars.add(uncopied_src_index),
            i.wrapping_sub(uncopied_src_index),
        );
        let _cmp = CmpLTImpl_u8_i32(c, 0x60);
        rt::check!(_cmp, V8_Fatal, c"c < 0x60");
        Self::internal_AppendCStringUnchecked_i8_ptr_87976(
            this,
            (*JsonEscapeTable.p()).offset((c as i32).wrapping_mul(kJsonEscapeTableEntrySize) as isize),
        );
        1
    }

    #[inline(always)]
    pub unsafe fn AppendEscapedChar_u16(
        this: *mut Self,
        chars: *const u16,
        length: usize,
        i: usize,
        uncopied_src_index: usize,
    ) -> usize {
        let c = *chars.add(i);
        OutBuffer::<u16>::Append_u16(
            &raw mut (*this).buffer_,
            chars.add(uncopied_src_index),
            i.wrapping_sub(uncopied_src_index),
        );
        if base_IsInRange_T_T_T_20_87e67(c, 0xD800, 0xDFFF) {
            rt::local!(double_to_radix_chars, [i8; kDoubleToRadixMaxChars as usize]);
            let double_to_radix_buffer = base_ArrayVector_T_243_ac2ff::<i8, 2200>(double_to_radix_chars);
            if c <= 0xDBFF && i.wrapping_add(1) < length {
                let next = *chars.add(i.wrapping_add(1));
                if base_IsInRange_T_T_T_20_87e67(next, 0xDC00, 0xDFFF) {
                    // The current and next characters form a surrogate pair.
                    Self::AppendCharacterUnchecked_u16(this, c);
                    Self::AppendCharacterUnchecked_u16(this, next);
                    return 2;
                }
            }
            // Lone surrogate.
            Self::internal_AppendCStringLiteralUnchecked_i8_array_ref_2285_fb7a7::<3>(
                this,
                c"\\u".as_ptr() as *const [i8; 3],
            );
            let hex = DoubleToRadixStringView(c as f64, 16, double_to_radix_buffer);
            Self::AppendStringUnchecked(this, hex);
            return 1;
        }
        let _cmp = CmpLTImpl_u16_i32(c, 0x60);
        rt::check!(_cmp, V8_Fatal, c"c < 0x60");
        Self::internal_AppendCStringUnchecked_i8_ptr_87976(
            this,
            (*JsonEscapeTable.p()).offset((c as i32).wrapping_mul(kJsonEscapeTableEntrySize) as isize),
        );
        1
    }

    pub unsafe fn internal_AppendStringScalar_u8_u8_ptr_usize_usize_usize_DisallowGarbageCollect_a0cb8(
        this: *mut Self,
        chars: *const u8,
        length: usize,
        start: usize,
        mut uncopied_src_index: usize,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        let mut needs_escaping = false;
        let mut i = start;
        while i < length {
            if DoNotEscape_u8(*chars.add(i)) {
                i = i.wrapping_add(1);
                continue;
            }
            needs_escaping = true;
            let advance = Self::internal_AppendEscapedChar_u8_u8_ptr_usize_usize_usize_3427_1272a(
                this,
                chars,
                length,
                i,
                uncopied_src_index,
            );
            i = i.wrapping_add(advance);
            uncopied_src_index = i;
        }
        if uncopied_src_index < length {
            OutBuffer::<u16>::internal_Append_u8_u8_ptr_usize_1861_b745c(
                &raw mut (*this).buffer_,
                chars.add(uncopied_src_index),
                length.wrapping_sub(uncopied_src_index),
            );
        }
        needs_escaping
    }

    pub unsafe fn AppendStringScalar_u16(
        this: *mut Self,
        chars: *const u16,
        length: usize,
        start: usize,
        mut uncopied_src_index: usize,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        let mut needs_escaping = false;
        let mut i = start;
        while i < length {
            if DoNotEscape_u16(*chars.add(i)) {
                i = i.wrapping_add(1);
                continue;
            }
            needs_escaping = true;
            let advance = Self::AppendEscapedChar_u16(this, chars, length, i, uncopied_src_index);
            i = i.wrapping_add(advance);
            uncopied_src_index = i;
        }
        if uncopied_src_index < length {
            OutBuffer::<u16>::Append_u16(
                &raw mut (*this).buffer_,
                chars.add(uncopied_src_index),
                length.wrapping_sub(uncopied_src_index),
            );
        }
        needs_escaping
    }

    #[inline(always)]
    pub unsafe fn internal_AppendStringSWAR_u8_u8_ptr_usize_usize_usize_DisallowGarbageCollect_e8099(
        this: *mut Self,
        chars: *const u8,
        length: usize,
        start: usize,
        uncopied_src_index: usize,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        let mut i = start;
        while i.wrapping_add(size_of::<u32>() / size_of::<u8>() - 1) < length {
            let packed = base_ReadUnalignedValue_usize_28_77a81::<u32>(chars.add(i) as usize);
            if NeedsEscape_u8_u32(packed) {
                return Self::internal_AppendStringScalar_u8_u8_ptr_usize_usize_usize_DisallowGarbageCollect_a0cb8(
                    this,
                    chars,
                    length,
                    i,
                    uncopied_src_index,
                    *no_gc,
                );
            }
            i = i.wrapping_add(FastJsonStringifier_AppendStringSWAR_stride);
        }
        if i < length {
            if length.wrapping_sub(uncopied_src_index) >= FastJsonStringifier_AppendStringSWAR_stride {
                let tail = base_ReadUnalignedValue_usize_28_77a81::<u32>(
                    chars.add(length).offset((FastJsonStringifier_AppendStringSWAR_stride as isize).wrapping_neg())
                        as usize,
                );
                if NeedsEscape_u8_u32(tail) {
                    return Self::internal_AppendStringScalar_u8_u8_ptr_usize_usize_usize_DisallowGarbageCollect_a0cb8(
                        this,
                        chars,
                        length,
                        i,
                        uncopied_src_index,
                        *no_gc,
                    );
                }
            } else {
                while i < length {
                    if !DoNotEscape_u8(*chars.add(i)) {
                        return Self::internal_AppendStringScalar_u8_u8_ptr_usize_usize_usize_DisallowGarbageCollect_a0cb8(this, chars, length, i, uncopied_src_index, *no_gc);
                    }
                    i = i.wrapping_add(1);
                }
            }
        }
        if uncopied_src_index < length {
            OutBuffer::<u16>::internal_Append_u8_u8_ptr_usize_1861_b745c(
                &raw mut (*this).buffer_,
                chars.add(uncopied_src_index),
                length.wrapping_sub(uncopied_src_index),
            );
        }
        false
    }

    #[inline(always)]
    pub unsafe fn AppendStringSWAR_u16(
        this: *mut Self,
        chars: *const u16,
        length: usize,
        start: usize,
        uncopied_src_index: usize,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        let mut i = start;
        while i.wrapping_add(size_of::<usize>() / size_of::<u16>() - 1) < length {
            let packed = base_ReadUnalignedValue_usize_28_77a81::<usize>(chars.add(i) as usize);
            if NeedsEscape_u16_usize(packed) {
                return Self::AppendStringScalar_u16(this, chars, length, i, uncopied_src_index, *no_gc);
            }
            i = i.wrapping_add(FastJsonStringifier_u16_AppendStringSWAR_u16_stride);
        }
        if i < length {
            if length.wrapping_sub(uncopied_src_index) >= FastJsonStringifier_u16_AppendStringSWAR_u16_stride {
                let tail = base_ReadUnalignedValue_usize_28_77a81::<usize>(
                    chars
                        .add(length)
                        .offset((FastJsonStringifier_u16_AppendStringSWAR_u16_stride as isize).wrapping_neg())
                        as usize,
                );
                if NeedsEscape_u16_usize(tail) {
                    return Self::AppendStringScalar_u16(this, chars, length, i, uncopied_src_index, *no_gc);
                }
            } else {
                while i < length {
                    if !DoNotEscape_u16(*chars.add(i)) {
                        return Self::AppendStringScalar_u16(this, chars, length, i, uncopied_src_index, *no_gc);
                    }
                    i = i.wrapping_add(1);
                }
            }
        }
        if uncopied_src_index < length {
            OutBuffer::<u16>::Append_u16(
                &raw mut (*this).buffer_,
                chars.add(uncopied_src_index),
                length.wrapping_sub(uncopied_src_index),
            );
        }
        false
    }

    #[inline(always)]
    pub unsafe fn internal_AppendStringSIMD_u8_u8_ptr_usize_DisallowGarbageCollection_ref_3523_a9120(
        this: *mut Self,
        chars: *const u8,
        length: usize,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        let mut needs_escaping = false;
        let mut uncopied_src_index: usize = 0; // Index of first char not copied yet.
        let mut block = chars;
        let end = chars.add(length);
        let tag = rt::room!(Simd<u8, 16>);
        let mask_0x20 = Set_Simd_u8_16_0(tag, 0x20);
        let mask_0x22 = Set_Simd_u8_16_0(tag, 0x22);
        let mask_0x5c = Set_Simd_u8_16_0(tag, 0x5c);
        while block.add(FastJsonStringifier_AppendStringSIMD_stride - 1) < end {
            'next: {
                let input = LoadU::<u8, 16>(tag, block);
                // TODO(floitsch): use operators for the comparisons when they are available
                // on RISC-V.
                let has_lt_0x20 = Lt_Vec128_u8_16(input, mask_0x20);
                let has_0x22 = Eq_Vec128_u8_16(input, mask_0x22);
                let has_0x5c = Eq_Vec128_u8_16(input, mask_0x5c);
                let result = Or_1978::<u8, 16>(Or_1978::<u8, 16>(has_lt_0x20, has_0x22), has_0x5c);
                // No character that needs escaping found in block.
                if AllFalse_Simd_u8_16_0(tag, result) {
                    break 'next;
                }
                needs_escaping = true;
                let index = FindKnownFirstTrue_Simd_u8_16_0(tag, result);
                let char_index = (rt::ptr_diff(block, chars) as usize).wrapping_add(index);
                let advance = Self::internal_AppendEscapedChar_u8_u8_ptr_usize_usize_usize_3427_1272a(
                    this,
                    chars,
                    length,
                    char_index,
                    uncopied_src_index,
                );
                uncopied_src_index = char_index.wrapping_add(advance);
                // Advance to character after the one that was found to need escaping.
                block = block.add(index.wrapping_add(advance));
                // Subtract stride as it will be added again at the beginning of the loop.
                block = block.offset((FastJsonStringifier_AppendStringSIMD_stride as isize).wrapping_neg());
            }
            block = block.add(FastJsonStringifier_AppendStringSIMD_stride);
        }
        // Handle remaining characters.
        let start_index = rt::ptr_diff(block, chars) as usize;
        Self::internal_AppendStringSWAR_u8_u8_ptr_usize_usize_usize_DisallowGarbageCollect_e8099(
            this,
            chars,
            length,
            start_index,
            uncopied_src_index,
            no_gc,
        ) || needs_escaping
    }

    #[inline(always)]
    pub unsafe fn AppendStringSIMD_u16(
        this: *mut Self,
        chars: *const u16,
        length: usize,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        let mut needs_escaping = false;
        let mut uncopied_src_index: usize = 0; // Index of first char not copied yet.
        let mut block = chars;
        let end = chars.add(length);
        let tag = rt::room!(Simd<u16, 8>);
        let mask_0x20 = Set_Simd_u16_8_0(tag, 0x20);
        let mask_0x22 = Set_Simd_u16_8_0(tag, 0x22);
        let mask_0x5c = Set_Simd_u16_8_0(tag, 0x5c);
        let mask_0xf800 = Set_Simd_u16_8_0(tag, 0xf800);
        let mask_0xd800 = Set_Simd_u16_8_0(tag, 0xd800);
        while block.add(FastJsonStringifier_u16_AppendStringSIMD_u16_stride - 1) < end {
            'next: {
                let input = LoadU::<u16, 8>(tag, block);
                // TODO(floitsch): use operators for the comparisons when they are available
                // on RISC-V.
                let has_lt_0x20 = Lt_Vec128_u16_8(input, mask_0x20);
                let has_0x22 = Eq_Vec128_u16_8(input, mask_0x22);
                let has_0x5c = Eq_Vec128_u16_8(input, mask_0x5c);
                let mut result = Or_1978::<u16, 8>(Or_1978::<u16, 8>(has_lt_0x20, has_0x22), has_0x5c);
                // Checks input >= 0xd800 && input <= 0xdfff.
                let has_surrogate = Eq_Vec128_u16_8(And::<u16, 8>(input, mask_0xf800), mask_0xd800);
                result = Or_1978::<u16, 8>(result, has_surrogate);
                // No character that needs escaping found in block.
                if AllFalse_Simd_u16_8_0(tag, result) {
                    break 'next;
                }
                needs_escaping = true;
                let index = FindKnownFirstTrue_Simd_u16_8_0(tag, result);
                let char_index = (rt::ptr_diff(block, chars) as usize).wrapping_add(index);
                let advance = Self::AppendEscapedChar_u16(this, chars, length, char_index, uncopied_src_index);
                uncopied_src_index = char_index.wrapping_add(advance);
                // Advance to character after the one that was found to need escaping.
                block = block.add(index.wrapping_add(advance));
                // Subtract stride as it will be added again at the beginning of the loop.
                block = block.offset((FastJsonStringifier_u16_AppendStringSIMD_u16_stride as isize).wrapping_neg());
            }
            block = block.add(FastJsonStringifier_u16_AppendStringSIMD_u16_stride);
        }
        // Handle remaining characters.
        let start_index = rt::ptr_diff(block, chars) as usize;
        Self::AppendStringSWAR_u16(this, chars, length, start_index, uncopied_src_index, no_gc) || needs_escaping
    }
}

impl FastJsonStringifier<u8> {
    #[inline(always)]
    pub unsafe fn internal_AppendCStringLiteralUnchecked_i8_array_ref_2285_96771<const N: usize>(
        this: *mut Self,
        literal: *const [i8; N],
    ) {
        // Note that the literal contains the zero char.
        let length: usize = N - 1;
        let chars = literal as *const u8;
        OutBuffer::<u8>::internal_Append_u8_u8_ptr_usize_1861_d115b(&raw mut (*this).buffer_, chars, length);
    }

    #[inline(always)]
    pub unsafe fn internal_AppendCStringLiteral_i8_array_ref_2294_88361<const N: usize>(
        this: *mut Self,
        literal: *const [i8; N],
    ) {
        // Note that the literal contains the zero char.
        let length: usize = N - 1;
        Self::EnsureCapacity(this, length);
        Self::internal_AppendCStringLiteralUnchecked_i8_array_ref_2285_96771::<N>(this, literal);
    }

    #[inline(always)]
    pub unsafe fn SerializeString(
        this: *mut Self,
        obj: Tagged_HeapObject,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> FastJsonStringifierResult {
        CHANGE_ENCODING
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArrayElement_Tagged_FixedDoubleArray_u32_u32_3099_03c57(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedDoubleArray, Tagged_HeapObject>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        if FixedDoubleArray::is_the_hole_Isolate_ptr(elements.op_arrow(), (*this).isolate_, i) {
            // "null" + optional comma
            if !Self::EnsureCapacity(this, 5) {
                return SLOW_PATH;
            }
            FastJsonStringifier::<u8>::internal_SeparatorUnchecked_bool_b1758(this, i > 0);
            Self::internal_AppendCStringLiteralUnchecked_i8_array_ref_2285_96771::<5>(
                this,
                c"null".as_ptr() as *const [i8; 5],
            );
            return SUCCESS;
        }
        FastJsonStringifier::<u8>::internal_Separator_bool_80c51(this, i > 0);
        FastJsonStringifier::<u8>::internal_SerializeDouble_f64_6023a(
            this,
            FixedDoubleArray::get_scalar(elements.op_arrow(), i),
        );
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArrayElement_Tagged_FixedArray_u32_u32_3099_0542d(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        if FixedArray::is_the_hole(elements.op_arrow(), (*this).isolate_, i) {
            // "null" + optional comma
            if !Self::EnsureCapacity(this, 5) {
                return SLOW_PATH;
            }
            FastJsonStringifier::<u8>::internal_SeparatorUnchecked_bool_b1758(this, i > 0);
            Self::internal_AppendCStringLiteralUnchecked_i8_array_ref_2285_96771::<5>(
                this,
                c"null".as_ptr() as *const [i8; 5],
            );
            return SUCCESS;
        }
        FastJsonStringifier::<u8>::internal_Separator_bool_80c51(this, i > 0);
        FastJsonStringifier::<u8>::internal_SerializeSmi_Tagged_Smi_8f083(
            this,
            Cast_Smi_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    elements.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArrayElement_Tagged_FixedDoubleArray_u32_u32_3099_f6345(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedDoubleArray, Tagged_HeapObject>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<u8>::internal_Separator_bool_80c51(this, i > 0);
        FastJsonStringifier::<u8>::internal_SerializeDouble_f64_6023a(
            this,
            FixedDoubleArray::get_scalar(elements.op_arrow(), i),
        );
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArrayElement_Tagged_FixedArray_u32_u32_3099_96d85(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<u8>::internal_Separator_bool_80c51(this, i > 0);
        FastJsonStringifier::<u8>::internal_SerializeSmi_Tagged_Smi_8f083(
            this,
            Cast_Smi_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    elements.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        SUCCESS
    }
}

impl FastJsonStringifier<u16> {
    #[inline(always)]
    pub unsafe fn internal_AppendCStringLiteralUnchecked_i8_array_ref_2285_fb7a7<const N: usize>(
        this: *mut Self,
        literal: *const [i8; N],
    ) {
        // Note that the literal contains the zero char.
        let length: usize = N - 1;
        let chars = literal as *const u8;
        OutBuffer::<u16>::internal_Append_u8_u8_ptr_usize_1861_b745c(&raw mut (*this).buffer_, chars, length);
    }

    #[inline(always)]
    pub unsafe fn internal_AppendCStringLiteral_i8_array_ref_2294_4a6a1<const N: usize>(
        this: *mut Self,
        literal: *const [i8; N],
    ) {
        // Note that the literal contains the zero char.
        let length: usize = N - 1;
        Self::EnsureCapacity(this, length);
        Self::internal_AppendCStringLiteralUnchecked_i8_array_ref_2285_fb7a7::<N>(this, literal);
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArrayElement_Tagged_FixedDoubleArray_u32_u32_3099_47e69(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedDoubleArray, Tagged_HeapObject>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        if FixedDoubleArray::is_the_hole_Isolate_ptr(elements.op_arrow(), (*this).isolate_, i) {
            // "null" + optional comma
            if !Self::EnsureCapacity(this, 5) {
                return SLOW_PATH;
            }
            FastJsonStringifier::<u16>::internal_SeparatorUnchecked_bool_09edd(this, i > 0);
            Self::internal_AppendCStringLiteralUnchecked_i8_array_ref_2285_fb7a7::<5>(
                this,
                c"null".as_ptr() as *const [i8; 5],
            );
            return SUCCESS;
        }
        FastJsonStringifier::<u16>::internal_Separator_bool_aa642(this, i > 0);
        FastJsonStringifier::<u16>::internal_SerializeDouble_f64_b07c6(
            this,
            FixedDoubleArray::get_scalar(elements.op_arrow(), i),
        );
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArrayElement_Tagged_FixedArray_u32_u32_3099_8caaf(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        if FixedArray::is_the_hole(elements.op_arrow(), (*this).isolate_, i) {
            // "null" + optional comma
            if !Self::EnsureCapacity(this, 5) {
                return SLOW_PATH;
            }
            FastJsonStringifier::<u16>::internal_SeparatorUnchecked_bool_09edd(this, i > 0);
            Self::internal_AppendCStringLiteralUnchecked_i8_array_ref_2285_fb7a7::<5>(
                this,
                c"null".as_ptr() as *const [i8; 5],
            );
            return SUCCESS;
        }
        FastJsonStringifier::<u16>::internal_Separator_bool_aa642(this, i > 0);
        FastJsonStringifier::<u16>::internal_SerializeSmi_Tagged_Smi_57a3b(
            this,
            Cast_Smi_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    elements.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArrayElement_Tagged_FixedDoubleArray_u32_u32_3099_c7bc1(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedDoubleArray, Tagged_HeapObject>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<u16>::internal_Separator_bool_aa642(this, i > 0);
        FastJsonStringifier::<u16>::internal_SerializeDouble_f64_b07c6(
            this,
            FixedDoubleArray::get_scalar(elements.op_arrow(), i),
        );
        SUCCESS
    }

    #[inline(always)]
    pub unsafe fn internal_SerializeFixedArrayElement_Tagged_FixedArray_u32_u32_3099_94125(
        this: *mut Self,
        elements: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<u16>::internal_Separator_bool_aa642(this, i > 0);
        FastJsonStringifier::<u16>::internal_SerializeSmi_Tagged_Smi_57a3b(
            this,
            Cast_Smi_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    elements.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        SUCCESS
    }
}

pub const kGlobalInterruptBudget: u32 = 200000;

pub const kArrayInterruptLength: u32 = 4000;

#[inline(always)]
pub unsafe fn CanFastSerializeJSArrayFastPath(
    object: internal_Tagged_c3d49<JSArray, Tagged_HeapObject>,
    initial_proto: Tagged_HeapObject,
    isolate: *mut Isolate,
) -> bool {
    // Check if the prototype is the initial array prototype without interesting
    // properties (toJSON).
    let map = HeapObject::map(object.op_arrow() as *const HeapObject);
    if Map::may_have_interesting_properties(map.op_arrow()) {
        return false;
    }
    let proto = Map::prototype(map.op_arrow()).base;
    // Note: This will also fail for sub-objects in different native contexts.
    // This should be rare and bailing-out to the slow-path is fine.
    proto.base.op_eq::<1>(initial_proto.base)
}

#[inline(always)]
pub unsafe fn CanFastSerializeJSObjectFastPath(
    object: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    initial_proto: Tagged_HeapObject,
    map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    isolate: *mut Isolate,
) -> bool {
    if IsCustomElementsReceiverMap(map) {
        return false;
    }
    if !JSReceiver::HasFastProperties(object.op_arrow() as *const JSReceiver) {
        return false;
    }
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let elements = JSObject::elements(object.op_arrow());
    if elements.base.base.op_ne::<1>(roots.empty_fixed_array().base.base.base)
        && elements.base.base.op_ne::<1>(roots.empty_slow_element_dictionary().base.base.base)
    {
        return false;
    }
    if Map::may_have_interesting_properties(map.op_arrow()) {
        return false;
    }
    let proto = Map::prototype(map.op_arrow()).base;
    // Note: This will also fail for sub-objects in different native contexts.
    // This should be rare and bailing-out to the slow-path is fine.
    proto.base.op_eq::<1>(initial_proto.base)
}

/// sizeof(string) includes \0.
pub const FastJsonStringifier_SerializeSmi_kBufferSize: u32 = (size_of::<[i8; 12]>() - 1) as u32;

pub const FastJsonStringifier_SerializeDouble_kBufferSize: u32 = 100;

/// The worst case length of an escaped character is 6. Shifting the string
/// length left by 3 is a more pessimistic estimate, but faster to calculate.
pub unsafe fn MaxEscapedStringLength(length: usize) -> usize { length << 3 }

pub unsafe fn GetBuiltin(
    isolate: *mut Isolate,
    obj: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    name: DirectHandle<Name>,
) -> Builtin {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let obj_handle = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSObject>(obj, isolate);
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
        it,
        isolate,
        DirectHandle::<JSAny>::new_T_669::<JSObject>(obj_handle),
        name,
        DirectHandle::<JSAny>::new_T_669::<JSObject>(obj_handle),
        LookupIterator::DEFAULT,
    );
    if !LookupIterator::IsFound(it) {
        return builtin::NoBuiltinId;
    }
    if LookupIterator::state(it) != LookupIterator::DATA {
        return builtin::NoBuiltinId;
    }
    let fun = DirectHandle::<Object>::internal_new_T_674_f08ef(LookupIterator::GetDataValue(
        it,
        StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(false),
    ));
    if !IsJSFunction(fun.internal_op_deref_const_1a7e3()) {
        return builtin::NoBuiltinId;
    }
    Code::builtin_id(
        JSFunction::code(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                fun.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        )
        .op_arrow(),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2745<Char> {
    pub no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub this_: *mut FastJsonStringifier<Char>,
}

impl FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2745<u8> {
    #[inline]
    pub unsafe fn internal_call_Tagged_SeqOneByteString_const_bac4b(
        this: *const Self,
        str_: internal_Tagged_c3d49<SeqOneByteString, Tagged_HeapObject>,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<u8>::internal_SerializeString_SeqOneByteString_Tagged_HeapObject_DisallowGarbageCollection_ref_cafc5((*this).this_, str_.base, (*this).no_gc)
    }
}

impl FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2745<u16> {
    #[inline]
    pub unsafe fn internal_call_Tagged_SeqOneByteString_const_911f5(
        this: *const Self,
        str_: internal_Tagged_c3d49<SeqOneByteString, Tagged_HeapObject>,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<u16>::internal_SerializeString_SeqOneByteString_Tagged_HeapObject_DisallowGarbageCollection_ref_45ea3((*this).this_, str_.base, (*this).no_gc)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2748<Char> {
    pub no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub this_: *mut FastJsonStringifier<Char>,
}

impl FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2748<u8> {
    #[inline]
    pub unsafe fn internal_call_Tagged_SeqTwoByteString_const_493b1(
        this: *const Self,
        str_: internal_Tagged_c3d49<SeqTwoByteString, Tagged_HeapObject>,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<u8>::SerializeString((*this).this_, str_.base, *(*this).no_gc)
    }
}

impl FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2748<u16> {
    #[inline]
    pub unsafe fn internal_call_Tagged_SeqTwoByteString_const_2a1a9(
        this: *const Self,
        str_: internal_Tagged_c3d49<SeqTwoByteString, Tagged_HeapObject>,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<u16>::SerializeString_SeqTwoByteString((*this).this_, str_.base, (*this).no_gc)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2751<Char> {
    pub no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub this_: *mut FastJsonStringifier<Char>,
}

impl FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2751<u8> {
    #[inline]
    pub unsafe fn internal_call_Tagged_ExternalOneByteString_const_6241e(
        this: *const Self,
        str_: internal_Tagged_c3d49<ExternalOneByteString, Tagged_HeapObject>,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<u8>::internal_SerializeString_ExternalOneByteString_Tagged_HeapObject_DisallowGarbageCollection_ref_ff46c((*this).this_, str_.base, (*this).no_gc)
    }
}

impl FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2751<u16> {
    #[inline]
    pub unsafe fn internal_call_Tagged_ExternalOneByteString_const_7e36c(
        this: *const Self,
        str_: internal_Tagged_c3d49<ExternalOneByteString, Tagged_HeapObject>,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<u16>::internal_SerializeString_ExternalOneByteString_Tagged_HeapObject_DisallowGarbageCollection_ref_f8660((*this).this_, str_.base, (*this).no_gc)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2754<Char> {
    pub no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub this_: *mut FastJsonStringifier<Char>,
}

impl FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2754<u8> {
    #[inline]
    pub unsafe fn internal_call_Tagged_ExternalTwoByteString_const_117e5(
        this: *const Self,
        str_: internal_Tagged_c3d49<ExternalTwoByteString, Tagged_HeapObject>,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<u8>::SerializeString((*this).this_, str_.base, *(*this).no_gc)
    }
}

impl FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2754<u16> {
    #[inline]
    pub unsafe fn internal_call_Tagged_ExternalTwoByteString_const_9830b(
        this: *const Self,
        str_: internal_Tagged_c3d49<ExternalTwoByteString, Tagged_HeapObject>,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<u16>::SerializeString_ExternalTwoByteString((*this).this_, str_.base, (*this).no_gc)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2757<Char> {
    pub string: *mut internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2757<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        str_: internal_Tagged_c3d49<ThinString, Tagged_HeapObject>,
    ) -> FastJsonStringifierResult {
        internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_op_assign_T_758_80109::<InternalizedString>(
            (*this).string,
            ThinString::actual(str_.op_arrow()),
        );
        // UNDEFINED is misused here to indicate that we continue after
        // unwrapping.
        UNDEFINED
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2763<Char> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2763<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        str_: internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
    ) -> FastJsonStringifierResult {
        SLOW_PATH
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2764<Char> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2764<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        str_: internal_Tagged_c3d49<SlicedString, Tagged_HeapObject>,
    ) -> FastJsonStringifierResult {
        SLOW_PATH
    }
}

pub const FastJsonStringifier_AppendStringSWAR_stride: usize = size_of::<u32>() / size_of::<u8>();

pub const FastJsonStringifier_u16_AppendStringSWAR_u16_stride: usize = size_of::<usize>() / size_of::<u16>();

pub const FastJsonStringifier_AppendStringSIMD_stride: usize = 16;

pub const FastJsonStringifier_u16_AppendStringSIMD_u16_stride: usize = 8;

pub unsafe fn CanUseFastStringifier(replacer: DirectHandle<JSAny>, gap: DirectHandle<Object>) -> bool {
    // TODO(pthier): Support gap on fast-path.
    (*v8_flags.p()).json_stringify_fast_path.to_bool()
        && IsUndefined(replacer.internal_op_deref_const_8c205().base)
        && IsUndefined(gap.internal_op_deref_const_1a7e3())
}

pub unsafe fn FastJsonStringify(mut isolate: *mut Isolate, object: Handle<JSAny>) -> MaybeDirectHandle<Object> {
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    rt::local!(one_byte_stringifier, FastJsonStringifier<u8>);
    FastJsonStringifier::<u8>::ctor(one_byte_stringifier, isolate);
    let _one_byte_stringifier = rt::guard(one_byte_stringifier);
    rt::local!(two_byte_stringifier, optional_FastJsonStringifier_u16);
    optional_FastJsonStringifier_u16::ctor(two_byte_stringifier);
    let _two_byte_stringifier = rt::guard(two_byte_stringifier);
    let mut result = FastJsonStringifier::<u8>::SerializeObject(
        one_byte_stringifier,
        object.internal_op_deref_const_fd519(),
        &raw const no_gc,
    );
    let mut result_is_one_byte = true;
    if result == CHANGE_ENCODING {
        optional_FastJsonStringifier_u16::__Cr_emplace_Isolate_ptr_ref_0_Isolate_ptr_ref_467_174c5(
            two_byte_stringifier,
            &raw mut isolate,
        );
        result = FastJsonStringifier::<u16>::ResumeFrom_u8(
            optional_FastJsonStringifier_u16::__Cr_op_arrow_f3827(two_byte_stringifier),
            one_byte_stringifier,
            &raw const no_gc,
        );
        result_is_one_byte = false;
    }
    if result == SUCCESS {
        if result_is_one_byte {
            let length = FastJsonStringifier::<u8>::ResultLength(one_byte_stringifier);
            let mut ret_ = DirectHandle::<SeqOneByteString>::new();
            if length > String_::kMaxLength as usize {
                let isolate_2 = isolate;
                Isolate::Throw(
                    isolate_2,
                    Factory::NewInvalidStringLengthError(Isolate::factory(isolate_2)).internal_op_deref_const_1a7e3(),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            if !FactoryBase::<Factory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                length as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .internal_To_T_const_85_50569(&raw mut ret_)
            {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            FastJsonStringifier::<u8>::CopyResultTo_u8(
                one_byte_stringifier,
                SeqOneByteString::GetChars(ret_.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc),
            );
            return MaybeDirectHandle::<Object>::new_T_259::<SeqOneByteString>(ret_);
        } else {
            let one_byte_length = FastJsonStringifier::<u8>::ResultLength(one_byte_stringifier);
            let two_byte_length = FastJsonStringifier::<u16>::ResultLength(
                optional_FastJsonStringifier_u16::__Cr_op_arrow_f3827(two_byte_stringifier),
            );
            let total_length = one_byte_length.wrapping_add(two_byte_length);
            let mut ret_ = DirectHandle::<SeqTwoByteString>::new();
            if total_length > String_::kMaxLength as usize {
                let isolate_3 = isolate;
                Isolate::Throw(
                    isolate_3,
                    Factory::NewInvalidStringLengthError(Isolate::factory(isolate_3)).internal_op_deref_const_1a7e3(),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            if !FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                total_length as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .internal_To_T_const_85_50569(&raw mut ret_)
            {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            let chars = SeqTwoByteString::GetChars(ret_.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc);
            if one_byte_length > 0 {
                FastJsonStringifier::<u8>::internal_CopyResultTo_u16_u16_ptr_2210_c2308(one_byte_stringifier, chars);
            }
            FastJsonStringifier::<u16>::internal_CopyResultTo_u16_u16_ptr_2210_a4aae(
                optional_FastJsonStringifier_u16::__Cr_op_arrow_f3827(two_byte_stringifier),
                chars.add(one_byte_length),
            );
            return MaybeDirectHandle::<Object>::new_T_259::<SeqTwoByteString>(ret_);
        }
    } else if result == UNDEFINED {
        return MaybeDirectHandle::<Object>::new_T_263::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
    } else if result == SLOW_PATH {
        // TODO(pthier): Resume instead of restarting.
        rt::local!(stringifier, JsonStringifier);
        JsonStringifier::ctor(stringifier, isolate);
        let _stringifier = rt::guard(stringifier);
        let undefined =
            Handle::<JSAny>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        return JsonStringifier::Stringify(
            stringifier,
            object,
            undefined,
            Handle::<Object>::new_T_172::<JSAny>(undefined),
        );
    }
    rt::check!(Isolate::has_exception(isolate), V8_Fatal, c"isolate->has_exception()");
    MaybeDirectHandle::<Object>::new()
}

pub unsafe fn JsonStringify(
    isolate: *mut Isolate,
    object: Handle<JSAny>,
    replacer: Handle<JSAny>,
    gap: Handle<Object>,
) -> MaybeDirectHandle<Object> {
    if CanUseFastStringifier(
        DirectHandle::<JSAny>::internal_new_T_674_f08ef(replacer),
        DirectHandle::<Object>::internal_new_T_674_f08ef(gap),
    ) {
        FastJsonStringify(isolate, object)
    } else {
        rt::local!(stringifier, JsonStringifier);
        JsonStringifier::ctor(stringifier, isolate);
        let _stringifier = rt::guard(stringifier);
        JsonStringifier::Stringify(stringifier, object, replacer, gap)
    }
}
