// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-strings.cc

use crate::include::v8_maybe::kNullMaybe;
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::SmallVector_i32_2;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AddStringConstantAndInternalizeVariant, AllocationHint, USE_DEFAULT_MINIMUM_CAPACITY,
    add_string_constant_and_internalize_variant, allocation_type, to_primitive_hint,
};
use crate::src::common::operation::operation;
use crate::src::copies::lib::__memory::allocator::allocator_i32;
use crate::src::copies::lib::initializer_list::initializer_list_i32;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_FixedArray, DirectHandle_FixedArrayBase, DirectHandle_Name, DirectHandle_Object,
    DirectHandle_SeqOneByteString, DirectHandle_SeqTwoByteString, DirectHandle_String_, HandleScope, Handle_HeapObject,
    Handle_Object, Handle_SimpleNameDictionary,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_String_;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::Heap;
use crate::src::numbers::conversions::NumberToUint32;
use crate::src::objects::casting::{
    Cast_600e, Cast_ConsString_String__Tagged, Cast_FeedbackVector_HeapObject_Handle, Cast_Object_MaybeObject_Tagged,
    Cast_SeqOneByteString_20ca, Cast_SeqTwoByteString_c239, Cast_String__Object_DirectHandle,
    Cast_String__Object_Tagged, Cast_String__String__DirectHandle, Cast_d0c5,
};
use crate::src::objects::dictionary::{Dictionary_0d07, SimpleNameDictionary};
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::feedback_vector::{FeedbackNexus, FeedbackVector};
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::hash_table::HashTable_83f8;
use crate::src::objects::heap_object::{IsConsString, IsInternalizedString_Tagged_HeapObject, IsString};
use crate::src::objects::objects::{ComparisonResultToBool, Object, SKIP_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::IsUndefined_Tagged_HeapObject;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    ConsString, SeqOneByteString, SeqTwoByteString, String_, String__FlatContent, String__Match,
    String__Match_CaptureState,
};
use crate::src::objects::tagged::{Tagged_FixedArray, Tagged_Object, Tagged_String_};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::string_builder::{
    StringBuilderConcatHelper_u16, StringBuilderConcatHelper_u8, StringBuilderConcatLength,
};
use crate::src::strings::unicode::Utf16;
use crate::src::utils::memcopy::{CopyChars_i8_u16, CopyChars_i8_u8, CopyChars_u16_u16, CopyChars_u8_u8};

pub unsafe fn Runtime_GetSubstitution(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetSubstitution(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetSubstitution(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let matched = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let subject = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 1));
    let position = RuntimeArguments::smi_value_at(&raw const args, 2);
    let replacement = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 3));
    let start_index = RuntimeArguments::smi_value_at(&raw const args, 4);
    // A simple match without captures.
    let prefix = Factory::NewSubString_String__DirectHandle(Isolate::factory(isolate), subject, 0, position as u32);
    let suffix = Factory::NewSubString_String__DirectHandle(
        Isolate::factory(isolate),
        subject,
        (position as u32).wrapping_add(String_::length(matched.op_arrow().op_arrow().op_arrow())),
        String_::length(subject.op_arrow().op_arrow().op_arrow()),
    );
    let mut match_ = __RT_impl_Runtime_GetSubstitution_SimpleMatch::new(matched, prefix, suffix);
    let mut result__ = DirectHandle_String_::new();
    let isolate__ = isolate;
    if !String_::GetSubstitution(isolate, &raw mut match_ as *mut String__Match, replacement, start_index as u32)
        .To_String_(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

// A simple match without captures.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_GetSubstitution_SimpleMatch_vtable {
    pub GetMatch: unsafe fn(*mut __RT_impl_Runtime_GetSubstitution_SimpleMatch) -> DirectHandle_String_,
    pub GetPrefix: unsafe fn(*mut __RT_impl_Runtime_GetSubstitution_SimpleMatch) -> DirectHandle_String_,
    pub GetSuffix: unsafe fn(*mut __RT_impl_Runtime_GetSubstitution_SimpleMatch) -> DirectHandle_String_,
    pub CaptureCount: unsafe fn(*mut __RT_impl_Runtime_GetSubstitution_SimpleMatch) -> i32,
    pub HasNamedCaptures: unsafe fn(*mut __RT_impl_Runtime_GetSubstitution_SimpleMatch) -> bool,
    pub GetCapture:
        unsafe fn(*mut __RT_impl_Runtime_GetSubstitution_SimpleMatch, i32, *mut bool) -> MaybeDirectHandle_String_,
    pub GetNamedCapture: unsafe fn(
        *mut __RT_impl_Runtime_GetSubstitution_SimpleMatch,
        usize,
        *mut String__Match_CaptureState,
    ) -> MaybeDirectHandle_String_,
    pub destroy: unsafe fn(*mut __RT_impl_Runtime_GetSubstitution_SimpleMatch),
    pub delete: unsafe fn(*mut __RT_impl_Runtime_GetSubstitution_SimpleMatch),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_GetSubstitution_SimpleMatch {
    pub base: String__Match,
    pub match_: DirectHandle_String_,
    pub prefix_: DirectHandle_String_,
    pub suffix_: DirectHandle_String_,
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
        match_: DirectHandle_String_,
        prefix: DirectHandle_String_,
        suffix: DirectHandle_String_,
    ) -> Self {
        let mut this = Self { base: String__Match::new(), match_, prefix_: prefix, suffix_: suffix };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const __RT_impl_Runtime_GetSubstitution_SimpleMatch_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetMatch(this: *mut Self) -> DirectHandle_String_ { (*this).match_ }

    #[inline]
    pub unsafe fn GetPrefix(this: *mut Self) -> DirectHandle_String_ { (*this).prefix_ }

    #[inline]
    pub unsafe fn GetSuffix(this: *mut Self) -> DirectHandle_String_ { (*this).suffix_ }

    #[inline]
    pub unsafe fn CaptureCount(this: *mut Self) -> i32 { 0 }

    #[inline]
    pub unsafe fn HasNamedCaptures(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn GetCapture(this: *mut Self, i: i32, capture_exists: *mut bool) -> MaybeDirectHandle_String_ {
        *capture_exists = false;
        MaybeDirectHandle_String_::new_String__DirectHandle_String_((*this).match_)
    }

    #[inline]
    pub unsafe fn GetNamedCapture(
        this: *mut Self,
        name: DirectHandle_String_,
        state: *mut String__Match_CaptureState,
    ) -> MaybeDirectHandle_String_ {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

// This may return an empty MaybeDirectHandle if an exception is thrown or
// we abort due to reaching the recursion limit.
pub unsafe fn StringReplaceOneCharWithString(
    isolate: *mut Isolate,
    subject: DirectHandle_String_,
    search: DirectHandle_String_,
    replace: DirectHandle_String_,
    found: *mut bool,
    mut recursion_limit: i32,
) -> MaybeDirectHandle_String_ {
    let stackLimitCheck = StackLimitCheck::new(isolate);
    if stackLimitCheck.HasOverflowed() || recursion_limit == 0 {
        return MaybeDirectHandle_String_::new();
    }
    recursion_limit = recursion_limit.wrapping_sub(1);
    if IsConsString(subject.op_deref().base) {
        let cons = Cast_ConsString_String__Tagged(subject.op_deref(), SourceLocation::CurrentIfDebug());
        let first = DirectHandle_String_::new_Tagged_String__Isolate_ptr(ConsString::first(cons.op_arrow()), isolate);
        let second = DirectHandle_String_::new_Tagged_String__Isolate_ptr(ConsString::second(cons.op_arrow()), isolate);
        let mut new_first = DirectHandle_String_::new();
        if !StringReplaceOneCharWithString(isolate, first, search, replace, found, recursion_limit)
            .ToHandle_String_(&raw mut new_first)
        {
            return MaybeDirectHandle_String_::new();
        }
        if *found {
            return FactoryBase_Factory::NewConsString_DirectHandle(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                new_first,
                second,
                allocation_type::kYoung,
            );
        }
        let mut new_second = DirectHandle_String_::new();
        if !StringReplaceOneCharWithString(isolate, second, search, replace, found, recursion_limit)
            .ToHandle_String_(&raw mut new_second)
        {
            return MaybeDirectHandle_String_::new();
        }
        if *found {
            return FactoryBase_Factory::NewConsString_DirectHandle(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                first,
                new_second,
                allocation_type::kYoung,
            );
        }
        MaybeDirectHandle_String_::new_String__DirectHandle_String_(subject)
    } else {
        let index = String_::IndexOf(isolate, subject, search, 0);
        if index == -1 {
            return MaybeDirectHandle_String_::new_String__DirectHandle_String_(subject);
        }
        *found = true;
        let first = Factory::NewSubString_String__DirectHandle(Isolate::factory(isolate), subject, 0, index as u32);
        let mut cons1 = DirectHandle_String_::new();
        if !FactoryBase_Factory::NewConsString_DirectHandle(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            first,
            replace,
            allocation_type::kYoung,
        )
        .To_String_(&raw mut cons1)
        {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let second = Factory::NewSubString_String__DirectHandle(
            Isolate::factory(isolate),
            subject,
            index.wrapping_add(1) as u32,
            String_::length(subject.op_arrow().op_arrow().op_arrow()),
        );
        FactoryBase_Factory::NewConsString_DirectHandle(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            cons1,
            second,
            allocation_type::kYoung,
        )
    }
}

pub unsafe fn Runtime_StringReplaceOneCharWithString(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringReplaceOneCharWithString(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringReplaceOneCharWithString(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut subject = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let search = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 1));
    let replace = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 2));
    // If the cons string tree is too deep, we simply abort the recursion and
    // retry with a flattened subject string.
    let kRecursionLimit: i32 = 0x1000;
    let mut found: bool = false;
    let mut result = DirectHandle_String_::new();
    if StringReplaceOneCharWithString(isolate, subject, search, replace, &raw mut found, kRecursionLimit)
        .ToHandle_String_(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base);
    }
    if Isolate::has_exception(isolate) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    subject = String_::Flatten_String__DirectHandle(isolate, subject, allocation_type::kYoung);
    if StringReplaceOneCharWithString(isolate, subject, search, replace, &raw mut found, kRecursionLimit)
        .ToHandle_String_(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base);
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
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringLastIndexOf(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringLastIndexOf(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    String_::LastIndexOf(
        isolate,
        DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0)),
        DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1)),
        DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
    )
}

pub unsafe fn Runtime_StringSubstring(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringSubstring(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringSubstring(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let string = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let start = RuntimeArguments::smi_value_at(&raw const args, 1);
    let end = RuntimeArguments::smi_value_at(&raw const args, 2);
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewSubString_String__DirectHandle(Isolate::factory(isolate), string, start as u32, end as u32)
            .op_deref()
            .base
            .base,
    )
}

pub unsafe fn Runtime_StringAdd(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringAdd(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringAdd(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let str1 = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let str2 = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 1));
    let mut result__ = DirectHandle_String_::new();
    let isolate__ = isolate;
    if !FactoryBase_Factory::NewConsString_DirectHandle(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        str1,
        str2,
        allocation_type::kYoung,
    )
    .To_String_(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn StringAdd_StringConstant_Internalize(
    isolate: *mut Isolate,
    mut lhs: DirectHandle_Object,
    mut rhs: DirectHandle_Object,
    maybe_feedback_vector: Handle_HeapObject,
    slot_index: i32,
    as_variant: AddStringConstantAndInternalizeVariant,
) -> Tagged_Object {
    let lhs_is_string_constant: bool = as_variant == add_string_constant_and_internalize_variant::kLhsIsStringConstant;
    let const_str_operand = *if lhs_is_string_constant { &raw mut lhs } else { &raw mut rhs };
    let mut other_operand = *if lhs_is_string_constant { &raw mut rhs } else { &raw mut lhs };
    let mut other_operand_string = DirectHandle_String_::new();
    if IsString(other_operand.op_deref()) {
        other_operand_string = Cast_String__Object_DirectHandle(other_operand, SourceLocation::CurrentIfDebug());
    } else {
        let isolate__ = isolate;
        if !Object::ToPrimitive_Object_DirectHandle(isolate, other_operand, to_primitive_hint::kDefault)
            .To_Object(&raw mut other_operand)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
        let isolate___2 = isolate;
        if !Object::ToString_Object_DirectHandle(isolate, other_operand).To_String_(&raw mut other_operand_string) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
    }
    let f = Isolate::factory(isolate);
    let other_operand_internalize: DirectHandle_String_ =
        if IsInternalizedString_Tagged_HeapObject(other_operand_string.op_deref().base) {
            DirectHandle_String_::new_InternalizedString_DirectHandle_InternalizedString(Cast_600e(
                other_operand_string,
                SourceLocation::CurrentIfDebug(),
            ))
        } else {
            Factory::InternalizeString_String__DirectHandle_String_(f, other_operand_string)
        };
    let lhs_internalize: DirectHandle_String_ = if lhs_is_string_constant {
        Cast_String__Object_DirectHandle(const_str_operand, SourceLocation::CurrentIfDebug())
    } else {
        Cast_String__String__DirectHandle(other_operand_internalize, SourceLocation::CurrentIfDebug())
    };
    let rhs_internalize: DirectHandle_String_ = if lhs_is_string_constant {
        Cast_String__String__DirectHandle(other_operand_internalize, SourceLocation::CurrentIfDebug())
    } else {
        Cast_String__Object_DirectHandle(const_str_operand, SourceLocation::CurrentIfDebug())
    };
    if IsUndefined_Tagged_HeapObject(maybe_feedback_vector.op_deref()) {
        let mut cons = DirectHandle_String_::new();
        let isolate___3 = isolate;
        if !FactoryBase_Factory::NewConsString_DirectHandle(
            f as *mut FactoryBase_Factory,
            lhs_internalize,
            rhs_internalize,
            allocation_type::kYoung,
        )
        .To_String_(&raw mut cons)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        return Tagged_Object::new_TaggedImpl_1_usize(
            Factory::InternalizeString_String__DirectHandle_String_(f, cons).op_deref().base.base,
        );
    }
    let feedback_vector =
        Cast_FeedbackVector_HeapObject_Handle(maybe_feedback_vector, SourceLocation::CurrentIfDebug());
    // The cache is stored in the extra slot of the feedback slot group.
    let slot = FeedbackVector::ToSlot(slot_index as isize);
    let mut nexus = rt::room!(FeedbackNexus);
    FeedbackNexus::ctor(&raw mut nexus, isolate, feedback_vector, slot);
    let cache_obj = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Cast_Object_MaybeObject_Tagged(
            FeedbackNexus::GetFeedbackExtra(&raw const nexus),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let mut cache = Handle_SimpleNameDictionary::new();
    if cache_obj
        .op_deref()
        .base
        .op_eq_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).uninitialized_symbol().base.base.base)
    {
        cache = HashTable_83f8::New_Isolate(isolate, 1, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
        FeedbackNexus::ConfigureStringAddInternalizeCache(&raw mut nexus, cache.op_deref());
    } else {
        cache = Cast_d0c5(cache_obj, SourceLocation::CurrentIfDebug());
    }
    let entry = HashTable_83f8::FindEntry_Isolate(
        &raw mut (*cache.op_arrow().op_arrow()).base.base,
        isolate,
        DirectHandle_Name::new_String__DirectHandle_String_(other_operand_internalize),
    );
    if entry.is_found() {
        let result = Dictionary_0d07::ValueAt(cache.op_arrow().op_arrow() as *mut Dictionary_0d07, entry);
        return result;
    }
    let mut cons = DirectHandle_String_::new();
    let isolate___4 = isolate;
    if !FactoryBase_Factory::NewConsString_DirectHandle(
        f as *mut FactoryBase_Factory,
        lhs_internalize,
        rhs_internalize,
        allocation_type::kYoung,
    )
    .To_String_(&raw mut cons)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
        );
    }
    let internalized = Factory::InternalizeString_String__DirectHandle_String_(f, cons);
    let new_cache = SimpleNameDictionary::Set(
        isolate,
        cache,
        DirectHandle_Name::new_String__DirectHandle_String_(other_operand_internalize),
        DirectHandle_Object::new_String__DirectHandle_String_(internalized),
    );
    if new_cache.op_deref().base.base.op_ne_1_usize(cache.op_deref().base.base) {
        FeedbackNexus::ConfigureStringAddInternalizeCache(&raw mut nexus, new_cache.op_deref());
    }
    Tagged_Object::new_TaggedImpl_1_usize(internalized.op_deref().base.base)
}

pub unsafe fn Runtime_StringAdd_LhsIsStringConstant_Internalize(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringAdd_LhsIsStringConstant_Internalize(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringAdd_LhsIsStringConstant_Internalize(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let lhs = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let rhs = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let maybe_feedback_vector = RuntimeArguments::at_HeapObject(&raw const args, 2);
    let slot_index = RuntimeArguments::tagged_index_value_at(&raw const args, 3);
    StringAdd_StringConstant_Internalize(
        isolate,
        DirectHandle_Object::new_String__DirectHandle_String_(lhs),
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
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringAdd_RhsIsStringConstant_Internalize(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringAdd_RhsIsStringConstant_Internalize(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let lhs = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let rhs = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 1));
    let maybe_feedback_vector = RuntimeArguments::at_HeapObject(&raw const args, 2);
    let slot_index = RuntimeArguments::tagged_index_value_at(&raw const args, 3);
    StringAdd_StringConstant_Internalize(
        isolate,
        lhs,
        DirectHandle_Object::new_String__DirectHandle_String_(rhs),
        maybe_feedback_vector,
        slot_index,
        add_string_constant_and_internalize_variant::kRhsIsStringConstant,
    )
}

pub unsafe fn Runtime_InternalizeString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_InternalizeString(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_InternalizeString(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _handles = rt::scoped(HandleScope::new(isolate));
    let string = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::InternalizeString_String__DirectHandle_String_(Isolate::factory(isolate), string).op_deref().base.base,
    )
}

pub unsafe fn Runtime_StringCharCodeAt(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringCharCodeAt(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringCharCodeAt(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut subject = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let i = NumberToUint32(RuntimeArguments::op_index(&raw const args, 1));
    // Flatten the string.  If someone wants to get a char at an index
    // in a cons string, it is likely that more indices will be
    // accessed.
    subject = String_::Flatten_String__DirectHandle(isolate, subject, allocation_type::kYoung);
    if i >= String_::length(subject.op_arrow().op_arrow().op_arrow()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Smi::FromInt(String_::Get(subject.op_arrow().op_arrow().op_arrow(), i) as i32).base,
    )
}

pub unsafe fn Runtime_StringCodePointAt(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringCodePointAt(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringCodePointAt(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut subject = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let i = NumberToUint32(RuntimeArguments::op_index(&raw const args, 1));
    // Flatten the string.  If someone wants to get a char at an index
    // in a cons string, it is likely that more indices will be
    // accessed.
    subject = String_::Flatten_String__DirectHandle(isolate, subject, allocation_type::kYoung);
    if i >= String_::length(subject.op_arrow().op_arrow().op_arrow()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base,
        );
    }
    let first_code_point = String_::Get(subject.op_arrow().op_arrow().op_arrow(), i) as i32;
    if (first_code_point & 0xFC00) != 0xD800 {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(first_code_point).base);
    }
    if i.wrapping_add(1) >= String_::length(subject.op_arrow().op_arrow().op_arrow()) {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(first_code_point).base);
    }
    let second_code_point = String_::Get(subject.op_arrow().op_arrow().op_arrow(), i.wrapping_add(1)) as i32;
    if (second_code_point & 0xFC00) != 0xDC00 {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(first_code_point).base);
    }
    let surrogate_offset: i32 = 0x10000 - (0xD800 << 10) - 0xDC00;
    Tagged_Object::new_TaggedImpl_1_usize(
        Smi::FromInt((first_code_point << 10).wrapping_add(second_code_point.wrapping_add(surrogate_offset))).base,
    )
}

pub unsafe fn Runtime_StringBuilderConcat(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringBuilderConcat(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringBuilderConcat(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array = DirectHandle_FixedArray::new_FixedArray(RuntimeArguments::at_FixedArray(&raw const args, 0));
    let array_length = RuntimeArguments::smi_value_at(&raw const args, 1);
    let special = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 2));
    let special_length = String_::length(special.op_arrow().op_arrow().op_arrow()) as i32;
    let mut one_byte = String_::IsOneByteRepresentation(special.op_arrow().op_arrow().op_arrow());
    let fixed_array: Tagged_FixedArray = array.op_deref();
    if array_length == 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string().base.base.base,
        );
    } else if array_length == 1 {
        let first = TaggedArrayBase_FixedArray_Object::get(
            fixed_array.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            0,
        );
        if IsString(first) {
            return first;
        }
    }
    let length: i32 = StringBuilderConcatLength(special_length, fixed_array, array_length, &raw mut one_byte);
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
        let mut answer = DirectHandle_SeqOneByteString::new();
        let isolate__ = isolate;
        if !FactoryBase_Factory::NewRawOneByteString(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            length as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        )
        .To_SeqOneByteString_DirectHandle_SeqOneByteString_ptr(&raw mut answer)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
        let no_gc = DisallowGarbageCollection::new();
        StringBuilderConcatHelper_u8(
            special.op_deref(),
            SeqOneByteString::GetChars(answer.op_arrow().op_arrow().op_arrow(), no_gc),
            array.op_deref(),
            array_length as u32,
        );
        Tagged_Object::new_TaggedImpl_1_usize(answer.op_deref().base.base)
    } else {
        let mut answer = DirectHandle_SeqTwoByteString::new();
        let isolate___2 = isolate;
        if !FactoryBase_Factory::NewRawTwoByteString(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            length as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        )
        .To_SeqTwoByteString_DirectHandle_SeqTwoByteString_ptr(&raw mut answer)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
        let no_gc = DisallowGarbageCollection::new();
        StringBuilderConcatHelper_u16(
            special.op_deref(),
            SeqTwoByteString::GetChars(answer.op_arrow().op_arrow().op_arrow(), no_gc),
            array.op_deref(),
            array_length as u32,
        );
        Tagged_Object::new_TaggedImpl_1_usize(answer.op_deref().base.base)
    }
}

pub unsafe fn Runtime_StringToArray(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringToArray(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringToArray(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut s = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let limit = NumberToUint32(RuntimeArguments::op_index(&raw const args, 1));
    s = String_::Flatten_String__DirectHandle(isolate, s, allocation_type::kYoung);
    let length = String_::length(s.op_arrow().op_arrow().op_arrow()).min(limit) as i32;
    let elements = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        length as u32,
        allocation_type::kYoung,
        AllocationHint::new(),
    ));
    let mut elements_are_initialized: bool = false;
    if String_::IsFlat(s.op_arrow().op_arrow().op_arrow())
        && String_::IsOneByteRepresentation(s.op_arrow().op_arrow().op_arrow())
    {
        let no_gc = DisallowGarbageCollection::new();
        let mut content = rt::room!(String__FlatContent);
        String_::GetFlatContent(&raw mut content, s.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
        // Use pre-initialized single characters to initialize all the elements.
        // This can be false if the string is sliced from an externalized
        // two-byte string that has only one-byte chars, in that case we will do
        // a LookupSingleCharacterStringFromCode for each of the characters.
        if String__FlatContent::IsOneByte(&raw const content) {
            let chars = String__FlatContent::ToOneByteVector(&raw const content);
            let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
            for i in 0..length {
                let value = Tagged_String_::new_ReadOnly_String_(
                    roots.single_character_string(*chars.op_index(i as usize) as i32),
                );
                // The single-character strings are in RO space so it should
                // be safe to skip the write barriers.
                TaggedArrayBase_FixedArray_Object::set(
                    elements.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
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
            let str_ = DirectHandle_Object::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                String_::Get(s.op_arrow().op_arrow().op_arrow(), i as u32),
            ));
            TaggedArrayBase_FixedArray_Object::set(
                elements.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                str_.op_deref(),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSArrayWithElements(
            Isolate::factory(isolate),
            DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(elements),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_StringLessThan(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringLessThan(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringLessThan(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let y = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 1));
    let result = String_::Compare(isolate, x, y);
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), ComparisonResultToBool(operation::kLessThan, result)).base.base,
    )
}

pub unsafe fn Runtime_StringLessThanOrEqual(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringLessThanOrEqual(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringLessThanOrEqual(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let y = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 1));
    let result = String_::Compare(isolate, x, y);
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), ComparisonResultToBool(operation::kLessThanOrEqual, result)).base.base,
    )
}

pub unsafe fn Runtime_StringGreaterThan(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringGreaterThan(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringGreaterThan(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let y = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 1));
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
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringGreaterThanOrEqual(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringGreaterThanOrEqual(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let y = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 1));
    let result = String_::Compare(isolate, x, y);
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), ComparisonResultToBool(operation::kGreaterThanOrEqual, result))
            .base
            .base,
    )
}

pub unsafe fn Runtime_StringEqual(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringEqual(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringEqual(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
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
    let x = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
        RuntimeArguments::at_String_(&raw const args, 0).op_deref(),
        isolate,
    );
    let y = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
        RuntimeArguments::at_String_(&raw const args, 1).op_deref(),
        isolate,
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), String_::Equals_Isolate_ptr(isolate, x, y)).base.base,
    )
}

pub unsafe fn Runtime_StringCompare(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringCompare(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringCompare(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let lhs = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
        Cast_String__Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug()),
        isolate,
    );
    let rhs = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
        Cast_String__Object_Tagged(RuntimeArguments::op_index(&raw const args, 1), SourceLocation::CurrentIfDebug()),
        isolate,
    );
    let result = String_::Compare(isolate, lhs, rhs);
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(result).base)
}

pub unsafe fn Runtime_FlattenString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_FlattenString(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FlattenString(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let str_ = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    Tagged_Object::new_TaggedImpl_1_usize(
        String_::Flatten_String__DirectHandle(isolate, str_, allocation_type::kYoung).op_deref().base.base,
    )
}

pub unsafe fn Runtime_StringMaxLength(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringMaxLength(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringMaxLength(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(String_::kMaxLength as i32).base)
}

pub unsafe fn CopyEscapedRaw_replacement_u8_SmallVector_i32_2(
    dst: *mut u8,
    src: *const u8,
    src_length: i32,
    indices: *const SmallVector_i32_2,
    no_gc: DisallowGarbageCollection,
) {
    let replacement_length: usize = 6;
    let mut prev_index: i32 = -1;
    let mut dst_index: i32 = 0;
    for index in rt::values(SmallVector_i32_2::begin(indices), SmallVector_i32_2::end(indices)) {
        let slice_start: i32 = prev_index.wrapping_add(1);
        let slice_end = index;
        if slice_end > slice_start {
            let slice_length: i32 = slice_end.wrapping_sub(slice_start);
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
        let remaining_length: i32 = src_length.wrapping_sub(prev_index).wrapping_sub(1);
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
    no_gc: DisallowGarbageCollection,
) {
    let replacement_length: usize = 6;
    let mut prev_index: i32 = -1;
    let mut dst_index: i32 = 0;
    for index in rt::values(SmallVector_i32_2::begin(indices), SmallVector_i32_2::end(indices)) {
        let slice_start: i32 = prev_index.wrapping_add(1);
        let slice_end = index;
        if slice_end > slice_start {
            let slice_length: i32 = slice_end.wrapping_sub(slice_start);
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
        let remaining_length: i32 = src_length.wrapping_sub(prev_index).wrapping_sub(1);
        CopyChars_u16_u16(
            dst.offset(dst_index as isize),
            src.offset(prev_index as isize).add(1),
            remaining_length as usize,
        );
    }
}

pub unsafe fn Runtime_StringEscapeQuotes(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringEscapeQuotes(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringEscapeQuotes(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut string = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let string_length = String_::length(string.op_arrow().op_arrow().op_arrow()) as i32;
    let quotes = DirectHandle_String_::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        b'"' as u16,
    ));
    string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
    let mut quote_index = String_::IndexOf(isolate, string, quotes, 0);
    // No quotes, nothing to do.
    if quote_index == -1 {
        return Tagged_Object::new_TaggedImpl_1_usize(string.op_deref().base.base);
    }
    // Find all quotes.
    rt::large!(indices, SmallVector_i32_2);
    SmallVector_i32_2::ctor_initializer_list_i32(
        indices,
        initializer_list_i32 { __begin_: &[quote_index] as *const [i32; 1] as *const i32, __size_: 1 },
        rt::zeroed!(allocator_i32),
    );
    let _indices = rt::guard(indices);
    while quote_index.wrapping_add(1) < string_length {
        quote_index = String_::IndexOf(isolate, string, quotes, quote_index.wrapping_add(1) as u32);
        if quote_index == -1 {
            break;
        }
        SmallVector_i32_2::emplace_back_i32_ref(indices, &raw mut quote_index);
    }
    let replace_length_factor: usize = 5;
    let result_length = (string_length as usize)
        .wrapping_add((SmallVector_i32_2::size(indices) as u32 as usize).wrapping_mul(replace_length_factor))
        as u32;
    let is_one_byte = String_::IsOneByteRepresentationUnderneath(string.op_deref());
    let mut result = DirectHandle_String_::new();
    if is_one_byte {
        let isolate__ = isolate;
        if !FactoryBase_Factory::NewRawOneByteString(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            result_length,
            allocation_type::kYoung,
            AllocationHint::new(),
        )
        .To_String_(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
    } else {
        let isolate___2 = isolate;
        if !FactoryBase_Factory::NewRawTwoByteString(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            result_length,
            allocation_type::kYoung,
            AllocationHint::new(),
        )
        .To_String_(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
    }
    let no_gc = DisallowGarbageCollection::new();
    let mut flat_string = rt::room!(String__FlatContent);
    String_::GetFlatContent(&raw mut flat_string, string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
    if is_one_byte {
        let string_vec = String__FlatContent::ToOneByteVector(&raw const flat_string);
        let dst = SeqOneByteString::GetChars(
            Cast_SeqOneByteString_20ca(result, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
            no_gc,
        );
        CopyEscapedRaw_replacement_u8_SmallVector_i32_2(dst, string_vec.data(), string_vec.length(), indices, no_gc);
    } else {
        let string_vec = String__FlatContent::ToUC16Vector(&raw const flat_string);
        let dst = SeqTwoByteString::GetChars(
            Cast_SeqTwoByteString_c239(result, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
            no_gc,
        );
        CopyEscapedRaw_replacement_u16_382b(dst, string_vec.data(), string_vec.length(), indices, no_gc);
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base)
}

pub static __RT_impl_Runtime_StringEscapeQuotes_replacement: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"&quot;"));

pub unsafe fn Runtime_StringIsWellFormed(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringIsWellFormed(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringIsWellFormed(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let string = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), String_::IsWellFormedUnicode(isolate, string)).base.base,
    )
}

pub unsafe fn Runtime_StringToWellFormed(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringToWellFormed(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringToWellFormed(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let source = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    if String_::IsWellFormedUnicode(isolate, source) {
        return Tagged_Object::new_TaggedImpl_1_usize(source.op_deref().base.base);
    }
    let length = String_::length(source.op_arrow().op_arrow().op_arrow()) as i32;
    let dest = DirectHandle_SeqTwoByteString::new_SeqTwoByteString(
        FactoryBase_Factory::NewRawTwoByteString(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            length as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        )
        .ToHandleChecked(),
    );
    let no_gc = DisallowGarbageCollection::new();
    let mut source_contents = rt::room!(String__FlatContent);
    String_::GetFlatContent(&raw mut source_contents, source.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
    let source_data: *const u16 = String__FlatContent::ToUC16Vector(&raw const source_contents).begin();
    let dest_data = SeqTwoByteString::GetChars(dest.op_arrow().op_arrow().op_arrow(), no_gc);
    Utf16::ReplaceUnpairedSurrogates(source_data, dest_data, length as usize);
    Tagged_Object::new_TaggedImpl_1_usize(dest.op_deref().base.base)
}
