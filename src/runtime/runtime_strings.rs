// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-strings.cc

use crate::include::v8_maybe::kNullMaybe;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::initializer_list::initializer_list;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::{SmallVector_i32_2, base_kInlineSize_be768};
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    AddStringConstantAndInternalizeVariant, AllocationHint, USE_DEFAULT_MINIMUM_CAPACITY,
    add_string_constant_and_internalize_variant, allocation_type, to_primitive_hint,
};
use crate::src::common::operation::operation;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::numbers::conversions::NumberToUint32;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_82c5b, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::dictionary::{Dictionary, SimpleNameDictionary, SimpleNameDictionaryShape};
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::feedback_vector::{FeedbackNexus, FeedbackVector};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_object::{HeapObject, IsConsString, IsInternalizedString_Tagged_HeapObject, IsString};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{ComparisonResultToBool, Object, SKIP_WRITE_BARRIER};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::IsUndefined_Tagged_HeapObject;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    ConsString, InternalizedString, SeqOneByteString, SeqTwoByteString, String_, String__FlatContent, String__Match,
    String__Match_CaptureState,
};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::union::MaybeObject;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::string_builder::{
    StringBuilderConcatHelper_u16, StringBuilderConcatHelper_u8, StringBuilderConcatLength,
};
use crate::src::strings::unicode::Utf16;
use crate::src::utils::memcopy::{CopyChars_i8_u16, CopyChars_i8_u8, CopyChars_u16_u16, CopyChars_u8_u8};

pub unsafe fn Runtime_GetSubstitution(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GetSubstitution(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetSubstitution(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let matched = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(0));
    let subject = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(1));
    let position = args.smi_value_at(2);
    let replacement = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(3));
    let start_index = args.smi_value_at(4);
    // A simple match without captures.
    let prefix = Factory::NewSubString_String__DirectHandle(Isolate::factory(isolate), subject, 0, position as u32);
    let suffix = Factory::NewSubString_String__DirectHandle(
        Isolate::factory(isolate),
        subject,
        (position as u32).wrapping_add(String_::length(matched.op_arrow().internal_op_arrow_const_e867b().op_arrow())),
        String_::length(subject.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    );
    let mut match_ = __RT_impl_Runtime_GetSubstitution_SimpleMatch::new(matched, prefix, suffix);
    let mut result = DirectHandle::<String_>::new();
    let isolate_2 = isolate;
    if !String_::GetSubstitution(isolate, &raw mut match_ as *mut String__Match, replacement, start_index as u32)
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

/// A simple match without captures.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_GetSubstitution_SimpleMatch_vtable {
    pub GetMatch: unsafe fn(*mut __RT_impl_Runtime_GetSubstitution_SimpleMatch) -> DirectHandle<String_>,
    pub GetPrefix: unsafe fn(*mut __RT_impl_Runtime_GetSubstitution_SimpleMatch) -> DirectHandle<String_>,
    pub GetSuffix: unsafe fn(*mut __RT_impl_Runtime_GetSubstitution_SimpleMatch) -> DirectHandle<String_>,
    pub CaptureCount: unsafe fn(*mut __RT_impl_Runtime_GetSubstitution_SimpleMatch) -> i32,
    pub HasNamedCaptures: unsafe fn(*mut __RT_impl_Runtime_GetSubstitution_SimpleMatch) -> bool,
    pub GetCapture:
        unsafe fn(*mut __RT_impl_Runtime_GetSubstitution_SimpleMatch, i32, *mut bool) -> MaybeDirectHandle<String_>,
    pub GetNamedCapture: unsafe fn(
        *mut __RT_impl_Runtime_GetSubstitution_SimpleMatch,
        usize,
        *mut String__Match_CaptureState,
    ) -> MaybeDirectHandle<String_>,
    pub destroy: unsafe fn(*mut __RT_impl_Runtime_GetSubstitution_SimpleMatch),
    pub delete: unsafe fn(*mut __RT_impl_Runtime_GetSubstitution_SimpleMatch),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_GetSubstitution_SimpleMatch {
    pub base: String__Match,
    pub match_: DirectHandle<String_>,
    pub prefix_: DirectHandle<String_>,
    pub suffix_: DirectHandle<String_>,
}

pub static __RT_impl_Runtime_GetSubstitution_SimpleMatch_VTABLE: rt::Const<(
    rt::VTable<__RT_impl_Runtime_GetSubstitution_SimpleMatch_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __RT_impl_Runtime_GetSubstitution_SimpleMatch_vtable {
        GetMatch: __RT_impl_Runtime_GetSubstitution_SimpleMatch::GetMatch,
        GetPrefix: __RT_impl_Runtime_GetSubstitution_SimpleMatch::GetPrefix,
        GetSuffix: __RT_impl_Runtime_GetSubstitution_SimpleMatch::GetSuffix,
        CaptureCount: __RT_impl_Runtime_GetSubstitution_SimpleMatch::CaptureCount,
        HasNamedCaptures: __RT_impl_Runtime_GetSubstitution_SimpleMatch::HasNamedCaptures,
        GetCapture: __RT_impl_Runtime_GetSubstitution_SimpleMatch::GetCapture,
        GetNamedCapture: |p0, p1, p2| unsafe {
            __RT_impl_Runtime_GetSubstitution_SimpleMatch::GetNamedCapture(p0, rt::same_bytes(p1), p2)
        },
        destroy: __RT_impl_Runtime_GetSubstitution_SimpleMatch::dtor,
        delete: |p0| unsafe {
            __RT_impl_Runtime_GetSubstitution_SimpleMatch::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl __RT_impl_Runtime_GetSubstitution_SimpleMatch {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { String__Match::dtor(this as *mut String__Match); }

    #[inline]
    pub unsafe fn new(
        match_: DirectHandle<String_>,
        prefix: DirectHandle<String_>,
        suffix: DirectHandle<String_>,
    ) -> Self {
        let mut this = Self { base: String__Match::new(), match_, prefix_: prefix, suffix_: suffix };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const __RT_impl_Runtime_GetSubstitution_SimpleMatch_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetMatch(this: *mut Self) -> DirectHandle<String_> { (*this).match_ }

    #[inline]
    pub unsafe fn GetPrefix(this: *mut Self) -> DirectHandle<String_> { (*this).prefix_ }

    #[inline]
    pub unsafe fn GetSuffix(this: *mut Self) -> DirectHandle<String_> { (*this).suffix_ }

    #[inline]
    pub unsafe fn CaptureCount(this: *mut Self) -> i32 { 0 }

    #[inline]
    pub unsafe fn HasNamedCaptures(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn GetCapture(this: *mut Self, i: i32, capture_exists: *mut bool) -> MaybeDirectHandle<String_> {
        *capture_exists = false;
        // Return arbitrary string handle.
        MaybeDirectHandle::<String_>::new_T_259::<String_>((*this).match_)
    }

    #[inline]
    pub unsafe fn GetNamedCapture(
        this: *mut Self,
        name: DirectHandle<String_>,
        state: *mut String__Match_CaptureState,
    ) -> MaybeDirectHandle<String_> {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

/// This may return an empty MaybeDirectHandle if an exception is thrown or
/// we abort due to reaching the recursion limit.
pub unsafe fn StringReplaceOneCharWithString(
    isolate: *mut Isolate,
    subject: DirectHandle<String_>,
    search: DirectHandle<String_>,
    replace: DirectHandle<String_>,
    found: *mut bool,
    mut recursion_limit: i32,
) -> MaybeDirectHandle<String_> {
    let stackLimitCheck = StackLimitCheck::new(isolate);
    if stackLimitCheck.HasOverflowed() || recursion_limit == 0 {
        return MaybeDirectHandle::<String_>::new();
    }
    recursion_limit = recursion_limit.wrapping_sub(1);
    if IsConsString(subject.internal_op_deref_const_6bcd5().base) {
        let cons = internal_Cast_T_SourceLocation_520_d1ea1::<String_, ConsString>(
            subject.internal_op_deref_const_6bcd5(),
            SourceLocation::CurrentIfDebug(),
        );
        let first =
            DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(ConsString::first(cons.op_arrow()), isolate);
        let second =
            DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(ConsString::second(cons.op_arrow()), isolate);
        let mut new_first = DirectHandle::<String_>::new();
        if !StringReplaceOneCharWithString(isolate, first, search, replace, found, recursion_limit)
            .internal_ToHandle_T_const_282_87837(&raw mut new_first)
        {
            return MaybeDirectHandle::<String_>::new();
        }
        if *found {
            return FactoryBase::<Factory>::internal_NewConsString_DirectHandle_DirectHandle_String__DirectHandle_String__Alloc_b479e(Isolate::factory(isolate) as *mut FactoryBase<Factory>, new_first, second, allocation_type::kYoung);
        }
        let mut new_second = DirectHandle::<String_>::new();
        if !StringReplaceOneCharWithString(isolate, second, search, replace, found, recursion_limit)
            .internal_ToHandle_T_const_282_87837(&raw mut new_second)
        {
            return MaybeDirectHandle::<String_>::new();
        }
        if *found {
            return FactoryBase::<Factory>::internal_NewConsString_DirectHandle_DirectHandle_String__DirectHandle_String__Alloc_b479e(Isolate::factory(isolate) as *mut FactoryBase<Factory>, first, new_second, allocation_type::kYoung);
        }
        MaybeDirectHandle::<String_>::new_T_259::<String_>(subject)
    } else {
        let index = String_::IndexOf(isolate, subject, search, 0);
        if index == -1 {
            return MaybeDirectHandle::<String_>::new_T_259::<String_>(subject);
        }
        *found = true;
        let first = Factory::NewSubString_String__DirectHandle(Isolate::factory(isolate), subject, 0, index as u32);
        let mut cons1 = DirectHandle::<String_>::new();
        if !FactoryBase::<Factory>::internal_NewConsString_DirectHandle_DirectHandle_String__DirectHandle_String__Alloc_b479e(Isolate::factory(isolate) as *mut FactoryBase<Factory>, first, replace, allocation_type::kYoung).internal_To_T_const_289_0bbc7(&raw mut cons1) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let second = Factory::NewSubString_String__DirectHandle(
            Isolate::factory(isolate),
            subject,
            index.wrapping_add(1) as u32,
            String_::length(subject.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        FactoryBase::<Factory>::internal_NewConsString_DirectHandle_DirectHandle_String__DirectHandle_String__Alloc_b479e(Isolate::factory(isolate) as *mut FactoryBase<Factory>, cons1, second, allocation_type::kYoung)
    }
}

pub unsafe fn Runtime_StringReplaceOneCharWithString(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringReplaceOneCharWithString(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringReplaceOneCharWithString(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut subject = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(0));
    let search = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(1));
    let replace = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(2));
    // If the cons string tree is too deep, we simply abort the recursion and
    // retry with a flattened subject string.
    let kRecursionLimit: i32 = 0x1000;
    let mut found = false;
    let mut result = DirectHandle::<String_>::new();
    if StringReplaceOneCharWithString(isolate, subject, search, replace, &raw mut found, kRecursionLimit)
        .internal_ToHandle_T_const_282_87837(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base);
    }
    if Isolate::has_exception(isolate) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    subject = String_::Flatten_String__DirectHandle(isolate, subject, allocation_type::kYoung);
    if StringReplaceOneCharWithString(isolate, subject, search, replace, &raw mut found, kRecursionLimit)
        .internal_ToHandle_T_const_282_87837(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base);
    }
    if Isolate::has_exception(isolate) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    // In case of empty handle and no exception we have stack overflow.
    Isolate::StackOverflow(isolate)
}

pub unsafe fn Runtime_StringLastIndexOf(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringLastIndexOf(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringLastIndexOf(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    String_::LastIndexOf(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1)),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
    )
}

pub unsafe fn Runtime_StringSubstring(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringSubstring(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringSubstring(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let string = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(0));
    let start = args.smi_value_at(1);
    let end = args.smi_value_at(2);
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewSubString_String__DirectHandle(Isolate::factory(isolate), string, start as u32, end as u32)
            .internal_op_deref_const_6bcd5()
            .base
            .base,
    )
}

pub unsafe fn Runtime_StringAdd(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringAdd(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringAdd(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let str1 = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(0));
    let str2 = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(1));
    let mut result = DirectHandle::<String_>::new();
    let isolate_2 = isolate;
    if !FactoryBase::<Factory>::internal_NewConsString_DirectHandle_DirectHandle_String__DirectHandle_String__Alloc_b479e(Isolate::factory(isolate) as *mut FactoryBase<Factory>, str1, str2, allocation_type::kYoung).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base);
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn StringAdd_StringConstant_Internalize(
    isolate: *mut Isolate,
    mut lhs: DirectHandle<Object>,
    mut rhs: DirectHandle<Object>,
    maybe_feedback_vector: Handle<HeapObject>,
    slot_index: i32,
    as_variant: AddStringConstantAndInternalizeVariant,
) -> Tagged_Object {
    let lhs_is_string_constant = as_variant == add_string_constant_and_internalize_variant::kLhsIsStringConstant;
    let const_str_operand = *if lhs_is_string_constant { &raw mut lhs } else { &raw mut rhs };
    let mut other_operand = *if lhs_is_string_constant { &raw mut rhs } else { &raw mut lhs };
    let mut other_operand_string = DirectHandle::<String_>::new();
    if IsString(other_operand.internal_op_deref_const_1a7e3()) {
        other_operand_string = internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
            other_operand,
            SourceLocation::CurrentIfDebug(),
        );
    } else {
        // According to spec we first have to do ToPrimitive and only then
        // ToString.
        // https://tc39.es/ecma262/#sec-applystringornumericbinaryoperator
        let isolate_2 = isolate;
        if !Object::ToPrimitive_Object_DirectHandle(isolate, other_operand, to_primitive_hint::kDefault)
            .internal_To_T_const_289_0bbc7(&raw mut other_operand)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
            );
        }
        let isolate_3 = isolate;
        if !Object::ToString_Object_DirectHandle(isolate, other_operand)
            .internal_To_T_const_289_0bbc7(&raw mut other_operand_string)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
    }
    let f = Isolate::factory(isolate);
    let other_operand_internalize: DirectHandle<String_> =
        if IsInternalizedString_Tagged_HeapObject(other_operand_string.internal_op_deref_const_6bcd5().base) {
            DirectHandle::<String_>::new_T_669::<InternalizedString>(internal_Cast_T_SourceLocation_520_cef79::<
                String_,
                InternalizedString,
            >(
                other_operand_string,
                SourceLocation::CurrentIfDebug(),
            ))
        } else {
            Factory::InternalizeString_String__DirectHandle_String_(f, other_operand_string)
        };
    let lhs_internalize: DirectHandle<String_> = if lhs_is_string_constant {
        internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(const_str_operand, SourceLocation::CurrentIfDebug())
    } else {
        internal_Cast_T_SourceLocation_520_cef79::<String_, String_>(
            other_operand_internalize,
            SourceLocation::CurrentIfDebug(),
        )
    };
    let rhs_internalize: DirectHandle<String_> = if lhs_is_string_constant {
        internal_Cast_T_SourceLocation_520_cef79::<String_, String_>(
            other_operand_internalize,
            SourceLocation::CurrentIfDebug(),
        )
    } else {
        internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(const_str_operand, SourceLocation::CurrentIfDebug())
    };
    if IsUndefined_Tagged_HeapObject(maybe_feedback_vector.internal_op_deref_const_34859()) {
        let mut cons = DirectHandle::<String_>::new();
        let isolate_4 = isolate;
        if !FactoryBase::<Factory>::internal_NewConsString_DirectHandle_DirectHandle_String__DirectHandle_String__Alloc_b479e(f as *mut FactoryBase<Factory>, lhs_internalize, rhs_internalize, allocation_type::kYoung).internal_To_T_const_289_0bbc7(&raw mut cons) {
            return Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base);
        }
        return Tagged_Object::new_TaggedImpl_1_usize(
            Factory::InternalizeString_String__DirectHandle_String_(f, cons).internal_op_deref_const_6bcd5().base.base,
        );
    }
    let feedback_vector = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, FeedbackVector>(
        maybe_feedback_vector,
        SourceLocation::CurrentIfDebug(),
    );
    // The cache is stored in the extra slot of the feedback slot group.
    let slot = FeedbackVector::ToSlot(slot_index as isize);
    rt::local!(nexus, FeedbackNexus);
    FeedbackNexus::ctor(nexus, isolate, feedback_vector, slot);
    let cache_obj = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        internal_Cast_T_SourceLocation_520_82c5b::<MaybeObject>(
            FeedbackNexus::GetFeedbackExtra(nexus),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let cache: Handle<SimpleNameDictionary>;
    if cache_obj
        .internal_op_deref_const_2e33d()
        .base
        .op_eq::<1>(ReadOnlyRoots::new_Isolate_ptr(isolate).uninitialized_symbol().base.base.base)
    {
        cache = HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::internal_New_Isolate_Isolate_ptr_u32_AllocationType_MinimumCapacity__0d386(isolate, 1, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
        FeedbackNexus::ConfigureStringAddInternalizeCache(nexus, cache.internal_op_deref_const_a21ff());
    } else {
        cache = internal_Cast_T_SourceLocation_520_d4b93::<Object, SimpleNameDictionary>(
            cache_obj,
            SourceLocation::CurrentIfDebug(),
        );
    }
    let entry = HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::FindEntry_DirectHandle_Name::<
        { SimpleNameDictionaryShape::kMatchNeedsHoleCheck },
        { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::internal_kEntrySize_ee09f },
        { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::internal_kElementsStartIndex_862f2 },
    >(
        cache.internal_op_arrow_const_e867b().op_arrow()
            as *mut HashTable<SimpleNameDictionary, SimpleNameDictionaryShape>,
        isolate,
        DirectHandle::<Name>::new_T_669::<String_>(other_operand_internalize),
    );
    if entry.is_found() {
        let result = Dictionary::<SimpleNameDictionary, SimpleNameDictionaryShape>::ValueAt::<
            { SimpleNameDictionary::kEntryValueIndex },
            { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::internal_kEntrySize_ee09f },
            { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::internal_kElementsStartIndex_862f2 },
        >(
            cache.internal_op_arrow_const_e867b().op_arrow()
                as *mut Dictionary<SimpleNameDictionary, SimpleNameDictionaryShape>,
            entry,
        );
        return result;
    }
    let mut cons = DirectHandle::<String_>::new();
    let isolate_5 = isolate;
    if !FactoryBase::<Factory>::internal_NewConsString_DirectHandle_DirectHandle_String__DirectHandle_String__Alloc_b479e(f as *mut FactoryBase<Factory>, lhs_internalize, rhs_internalize, allocation_type::kYoung).internal_To_T_const_289_0bbc7(&raw mut cons) {
        return Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base);
    }
    let internalized = Factory::InternalizeString_String__DirectHandle_String_(f, cons);
    let new_cache = SimpleNameDictionary::Set(
        isolate,
        cache,
        DirectHandle::<Name>::new_T_669::<String_>(other_operand_internalize),
        DirectHandle::<Object>::new_T_669::<String_>(internalized),
    );
    if new_cache.internal_op_deref_const_a21ff().base.base.op_ne::<1>(cache.internal_op_deref_const_a21ff().base.base) {
        FeedbackNexus::ConfigureStringAddInternalizeCache(nexus, new_cache.internal_op_deref_const_a21ff());
    }
    Tagged_Object::new_TaggedImpl_1_usize(internalized.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_StringAdd_LhsIsStringConstant_Internalize(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringAdd_LhsIsStringConstant_Internalize(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringAdd_LhsIsStringConstant_Internalize(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let lhs = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(0));
    let rhs = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let maybe_feedback_vector = args.at::<HeapObject>(2);
    let slot_index = args.tagged_index_value_at(3);
    StringAdd_StringConstant_Internalize(
        isolate,
        DirectHandle::<Object>::new_T_669::<String_>(lhs),
        rhs,
        maybe_feedback_vector,
        slot_index,
        add_string_constant_and_internalize_variant::kLhsIsStringConstant,
    )
}

pub unsafe fn Runtime_StringAdd_RhsIsStringConstant_Internalize(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringAdd_RhsIsStringConstant_Internalize(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringAdd_RhsIsStringConstant_Internalize(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let lhs = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let rhs = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(1));
    let maybe_feedback_vector = args.at::<HeapObject>(2);
    let slot_index = args.tagged_index_value_at(3);
    StringAdd_StringConstant_Internalize(
        isolate,
        lhs,
        DirectHandle::<Object>::new_T_669::<String_>(rhs),
        maybe_feedback_vector,
        slot_index,
        add_string_constant_and_internalize_variant::kRhsIsStringConstant,
    )
}

pub unsafe fn Runtime_InternalizeString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_InternalizeString(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_InternalizeString(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _handles = rt::scoped(HandleScope::new(isolate));
    let string = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(0));
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::InternalizeString_String__DirectHandle_String_(Isolate::factory(isolate), string)
            .internal_op_deref_const_6bcd5()
            .base
            .base,
    )
}

pub unsafe fn Runtime_StringCharCodeAt(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringCharCodeAt(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringCharCodeAt(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut subject = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(0));
    let i = NumberToUint32(args.op_index(1));
    // Flatten the string.  If someone wants to get a char at an index
    // in a cons string, it is likely that more indices will be
    // accessed.
    subject = String_::Flatten_String__DirectHandle(isolate, subject, allocation_type::kYoung);
    if i >= String_::length(subject.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Smi::FromInt(String_::Get(subject.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i) as i32).base,
    )
}

pub unsafe fn Runtime_StringCodePointAt(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringCodePointAt(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringCodePointAt(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut subject = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(0));
    let i = NumberToUint32(args.op_index(1));
    // Flatten the string.  If someone wants to get a char at an index
    // in a cons string, it is likely that more indices will be
    // accessed.
    subject = String_::Flatten_String__DirectHandle(isolate, subject, allocation_type::kYoung);
    if i >= String_::length(subject.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base,
        );
    }
    let first_code_point = String_::Get(subject.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i) as i32;
    if (first_code_point & 0xFC00) != 0xD800 {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(first_code_point).base);
    }
    if i.wrapping_add(1) >= String_::length(subject.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(first_code_point).base);
    }
    let second_code_point =
        String_::Get(subject.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i.wrapping_add(1)) as i32;
    if (second_code_point & 0xFC00) != 0xDC00 {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(first_code_point).base);
    }
    let surrogate_offset: i32 = 0x10000 - (0xD800 << 10) - 0xDC00;
    Tagged_Object::new_TaggedImpl_1_usize(
        Smi::FromInt((first_code_point << 10).wrapping_add(second_code_point.wrapping_add(surrogate_offset))).base,
    )
}

pub unsafe fn Runtime_StringBuilderConcat(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringBuilderConcat(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringBuilderConcat(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(args.at::<FixedArray>(0));
    let array_length = args.smi_value_at(1);
    let special = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(2));
    // This assumption is used by the slice encoding in one or two smis.
    let special_length = String_::length(special.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32;
    let mut one_byte = String_::IsOneByteRepresentation(special.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let fixed_array = array.internal_op_deref_const_6bcd5();
    if array_length == 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string().base.base.base,
        );
    } else if array_length == 1 {
        let first = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
            fixed_array.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            0,
        );
        if IsString(first) {
            return first;
        }
    }
    let length = StringBuilderConcatLength(special_length, fixed_array, array_length, &raw mut one_byte);
    if length == -1 {
        return Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).illegal_argument_string().base.base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if length == 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string().base.base.base,
        );
    }
    if one_byte {
        let mut answer = DirectHandle::<SeqOneByteString>::new();
        let isolate_2 = isolate;
        if !FactoryBase::<Factory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        )
        .internal_To_T_const_85_50569(&raw mut answer)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
            );
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        StringBuilderConcatHelper_u8(
            special.internal_op_deref_const_6bcd5(),
            SeqOneByteString::GetChars(answer.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc),
            array.internal_op_deref_const_6bcd5(),
            array_length as u32,
        );
        Tagged_Object::new_TaggedImpl_1_usize(answer.internal_op_deref_const_6bcd5().base.base)
    } else {
        let mut answer = DirectHandle::<SeqTwoByteString>::new();
        let isolate_3 = isolate;
        if !FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        )
        .internal_To_T_const_85_50569(&raw mut answer)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        StringBuilderConcatHelper_u16(
            special.internal_op_deref_const_6bcd5(),
            SeqTwoByteString::GetChars(answer.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc),
            array.internal_op_deref_const_6bcd5(),
            array_length as u32,
        );
        Tagged_Object::new_TaggedImpl_1_usize(answer.internal_op_deref_const_6bcd5().base.base)
    }
}

/// Converts a String to JSArray.
/// For example, "foo" => ["f", "o", "o"].
pub unsafe fn Runtime_StringToArray(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Converts a String to JSArray.
    // For example, "foo" => ["f", "o", "o"].
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringToArray(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringToArray(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut s = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(0));
    let limit = NumberToUint32(args.op_index(1));
    s = String_::Flatten_String__DirectHandle(isolate, s, allocation_type::kYoung);
    let length = String_::length(s.op_arrow().internal_op_arrow_const_e867b().op_arrow()).min(limit) as i32;
    let elements = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        ),
    );
    let mut elements_are_initialized = false;
    if String_::IsFlat(s.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        && String_::IsOneByteRepresentation(s.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut content = rt::room!(String__FlatContent);
        String_::GetFlatContent(
            &raw mut content,
            s.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
        // Use pre-initialized single characters to initialize all the elements.
        // This can be false if the string is sliced from an externalized
        // two-byte string that has only one-byte chars, in that case we will do
        // a LookupSingleCharacterStringFromCode for each of the characters.
        if String__FlatContent::IsOneByte(&raw const content) {
            let chars = String__FlatContent::ToOneByteVector(&raw const content);
            let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
            for i in 0..length {
                let value = internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<String_>(
                    roots.single_character_string(*chars.op_index(i as usize) as i32),
                );
                // The single-character strings are in RO space so it should
                // be safe to skip the write barriers.
                TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    i as u32,
                    Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
                    SKIP_WRITE_BARRIER,
                );
            }
            elements_are_initialized = true;
        }
    }
    if !elements_are_initialized {
        for i in 0..length {
            let str_ = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    String_::Get(s.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i as u32),
                ),
            );
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                str_.internal_op_deref_const_1a7e3(),
                kDefaultMode,
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSArrayWithElements(
            Isolate::factory(isolate),
            DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(elements),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

pub unsafe fn Runtime_StringLessThan(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringLessThan(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringLessThan(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(0));
    let y = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(1));
    let result = String_::Compare(isolate, x, y);
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), ComparisonResultToBool(operation::kLessThan, result)).base.base,
    )
}

pub unsafe fn Runtime_StringLessThanOrEqual(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringLessThanOrEqual(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringLessThanOrEqual(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(0));
    let y = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(1));
    let result = String_::Compare(isolate, x, y);
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), ComparisonResultToBool(operation::kLessThanOrEqual, result)).base.base,
    )
}

pub unsafe fn Runtime_StringGreaterThan(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringGreaterThan(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringGreaterThan(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(0));
    let y = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(1));
    let result = String_::Compare(isolate, x, y);
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), ComparisonResultToBool(operation::kGreaterThan, result)).base.base,
    )
}

pub unsafe fn Runtime_StringGreaterThanOrEqual(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringGreaterThanOrEqual(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringGreaterThanOrEqual(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(0));
    let y = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(1));
    let result = String_::Compare(isolate, x, y);
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), ComparisonResultToBool(operation::kGreaterThanOrEqual, result))
            .base
            .base,
    )
}

pub unsafe fn Runtime_StringEqual(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringEqual(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringEqual(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // This function can be called from Wasm: optimized Wasm code calls
    // straight to the "StringEqual" builtin, which tail-calls here. So on
    // the stack, the CEntryStub's EXIT frame will sit right on top of the
    // Wasm frame; and Wasm frames don't scan their outgoing parameters (in
    // order to support tail-calls between Wasm functions), while the EXIT
    // frame doesn't scan its incoming parameters (because it expects to be
    // called from JS).
    // Working around this by calling through a trampoline builtin is slow.
    // Teaching the stack walker to be smarter has proven to be difficult.
    // In the future, Conservative Stack Scanning will trivially solve the
    // problem. In the meantime, we can work around it by explicitly creating
    // handles here (rather than treating the on-stack arguments as handles).
    //
    // TODO(42203211): Don't create new handles here once direct handles and CSS
    // are enabled by default.
    let x = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
        args.at::<String_>(0).internal_op_deref_const_a21ff(),
        isolate,
    );
    let y = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
        args.at::<String_>(1).internal_op_deref_const_a21ff(),
        isolate,
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), String_::Equals_Isolate_ptr(isolate, x, y)).base.base,
    )
}

pub unsafe fn Runtime_StringCompare(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringCompare(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringCompare(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let lhs = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
            args.op_index(0),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let rhs = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
            args.op_index(1),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let result = String_::Compare(isolate, lhs, rhs);
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(result).base)
}

pub unsafe fn Runtime_FlattenString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_FlattenString(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FlattenString(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let str_ = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(0));
    Tagged_Object::new_TaggedImpl_1_usize(
        String_::Flatten_String__DirectHandle(isolate, str_, allocation_type::kYoung)
            .internal_op_deref_const_6bcd5()
            .base
            .base,
    )
}

pub unsafe fn Runtime_StringMaxLength(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringMaxLength(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringMaxLength(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(String_::kMaxLength as i32).base)
}

pub unsafe fn CopyEscapedRaw_replacement_u8_SmallVector_i32_2(
    dst: *mut u8,
    src: *const u8,
    src_length: i32,
    indices: *const SmallVector_i32_2,
    no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) {
    let replacement_length: usize = 6;
    let mut prev_index: i32 = -1; // Start at -1 to avoid special-casing the first match.
    let mut dst_index: i32 = 0;
    for index in rt::values(SmallVector_i32_2::begin_const(indices), SmallVector_i32_2::end_const(indices)) {
        let slice_start = prev_index.wrapping_add(1);
        let slice_end = index;
        if slice_end > slice_start {
            let slice_length = slice_end.wrapping_sub(slice_start);
            CopyChars_u8_u8(dst.offset(dst_index as isize), src.offset(slice_start as isize), slice_length as usize);
            dst_index = dst_index.wrapping_add(slice_length);
        }
        CopyChars_i8_u8(
            dst.offset(dst_index as isize),
            __RT_impl_Runtime_StringEscapeQuotes_replacement.p() as *const i8,
            replacement_length,
        );
        dst_index = dst_index.wrapping_add(replacement_length as i32);
        prev_index = index;
    }
    if prev_index < src_length.wrapping_sub(1) {
        let remaining_length = src_length.wrapping_sub(prev_index).wrapping_sub(1);
        CopyChars_u8_u8(
            dst.offset(dst_index as isize),
            src.offset(prev_index as isize).add(1),
            remaining_length as usize,
        );
    }
}

pub unsafe fn CopyEscapedRaw_replacement_u16_382b(
    dst: *mut u16,
    src: *const u16,
    src_length: i32,
    indices: *const SmallVector_i32_2,
    no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) {
    let replacement_length: usize = 6;
    let mut prev_index: i32 = -1; // Start at -1 to avoid special-casing the first match.
    let mut dst_index: i32 = 0;
    for index in rt::values(SmallVector_i32_2::begin_const(indices), SmallVector_i32_2::end_const(indices)) {
        let slice_start = prev_index.wrapping_add(1);
        let slice_end = index;
        if slice_end > slice_start {
            let slice_length = slice_end.wrapping_sub(slice_start);
            CopyChars_u16_u16(dst.offset(dst_index as isize), src.offset(slice_start as isize), slice_length as usize);
            dst_index = dst_index.wrapping_add(slice_length);
        }
        CopyChars_i8_u16(
            dst.offset(dst_index as isize),
            __RT_impl_Runtime_StringEscapeQuotes_replacement.p() as *const i8,
            replacement_length,
        );
        dst_index = dst_index.wrapping_add(replacement_length as i32);
        prev_index = index;
    }
    if prev_index < src_length.wrapping_sub(1) {
        let remaining_length = src_length.wrapping_sub(prev_index).wrapping_sub(1);
        CopyChars_u16_u16(
            dst.offset(dst_index as isize),
            src.offset(prev_index as isize).add(1),
            remaining_length as usize,
        );
    }
}

pub unsafe fn Runtime_StringEscapeQuotes(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringEscapeQuotes(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringEscapeQuotes(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut string = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(0));
    // Equivalent to global replacement `string.replace(/"/g, "&quot")`, but this
    // does not modify any global state (e.g. the regexp match info).

    let string_length = String_::length(string.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32;
    let quotes = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            b'"' as u16,
        ),
    );
    string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
    let mut quote_index = String_::IndexOf(isolate, string, quotes, 0);
    // No quotes, nothing to do.
    if quote_index == -1 {
        return Tagged_Object::new_TaggedImpl_1_usize(string.internal_op_deref_const_6bcd5().base.base);
    }
    // Find all quotes.
    rt::local!(indices, SmallVector_i32_2);
    SmallVector_i32_2::base_ctor_T_T_d881b::<{ base_kInlineSize_be768 }>(
        indices,
        initializer_list::<i32> { __begin_: &[quote_index] as *const [i32; 1] as *const i32, __size_: 1 },
        rt::zeroed!(allocator<i32>),
    );
    let _indices = rt::guard(indices);
    while quote_index.wrapping_add(1) < string_length {
        quote_index = String_::IndexOf(isolate, string, quotes, quote_index.wrapping_add(1) as u32);
        if quote_index == -1 {
            break;
        }
        SmallVector_i32_2::base_emplace_back_T_219_b70d1(indices, &raw mut quote_index);
    }
    // original '"'
    let replace_length_factor: usize = 5;
    let result_length = (string_length as usize)
        .wrapping_add((SmallVector_i32_2::size(indices) as u32 as usize).wrapping_mul(replace_length_factor))
        as u32;
    let is_one_byte = String_::IsOneByteRepresentationUnderneath(string.internal_op_deref_const_6bcd5());
    let mut result = DirectHandle::<String_>::new();
    if is_one_byte {
        let isolate_2 = isolate;
        if !FactoryBase::<Factory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            result_length,
            allocation_type::kYoung,
            AllocationHint::new(),
        )
        .internal_To_T_const_85_94851::<String_>(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
            );
        }
    } else {
        let isolate_3 = isolate;
        if !FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            result_length,
            allocation_type::kYoung,
            AllocationHint::new(),
        )
        .internal_To_T_const_85_94851::<String_>(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
    }
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let mut flat_string = rt::room!(String__FlatContent);
    String_::GetFlatContent(
        &raw mut flat_string,
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        &raw const no_gc,
    );
    if is_one_byte {
        let string_vec = String__FlatContent::ToOneByteVector(&raw const flat_string);
        let dst = SeqOneByteString::GetChars(
            internal_Cast_T_SourceLocation_520_cef79::<String_, SeqOneByteString>(
                result,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow()
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        );
        CopyEscapedRaw_replacement_u8_SmallVector_i32_2(dst, string_vec.data(), string_vec.length(), indices, no_gc);
    } else {
        let string_vec = String__FlatContent::ToUC16Vector(&raw const flat_string);
        let dst = SeqTwoByteString::GetChars(
            internal_Cast_T_SourceLocation_520_cef79::<String_, SeqTwoByteString>(
                result,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow()
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            no_gc,
        );
        CopyEscapedRaw_replacement_u16_382b(dst, string_vec.data(), string_vec.length(), indices, no_gc);
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

pub static __RT_impl_Runtime_StringEscapeQuotes_replacement: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"&quot;"));

pub unsafe fn Runtime_StringIsWellFormed(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringIsWellFormed(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringIsWellFormed(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let string = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(0));
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), String_::IsWellFormedUnicode(isolate, string)).base.base,
    )
}

pub unsafe fn Runtime_StringToWellFormed(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringToWellFormed(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringToWellFormed(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let source = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(0));
    if String_::IsWellFormedUnicode(isolate, source) {
        return Tagged_Object::new_TaggedImpl_1_usize(source.internal_op_deref_const_6bcd5().base.base);
    }
    // String::IsWellFormedUnicode would have returned true above otherwise.
    let length = String_::length(source.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32;
    let dest = DirectHandle::<SeqTwoByteString>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        )
        .ToHandleChecked(),
    );
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let mut source_contents = rt::room!(String__FlatContent);
    String_::GetFlatContent(
        &raw mut source_contents,
        source.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        &raw const no_gc,
    );
    let source_data = String__FlatContent::ToUC16Vector(&raw const source_contents).begin();
    let dest_data = SeqTwoByteString::GetChars(dest.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc);
    Utf16::ReplaceUnpairedSurrogates(source_data, dest_data, length as usize);
    Tagged_Object::new_TaggedImpl_1_usize(dest.internal_op_deref_const_6bcd5().base.base)
}
