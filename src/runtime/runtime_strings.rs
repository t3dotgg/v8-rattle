// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-strings.cc

use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::src::base::logging::unreachable;
use crate::src::base::small_vector::SmallVector;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AddStringConstantAndInternalizeVariant, AllocationHint, AllocationType, MinimumCapacity, ToPrimitiveHint,
};
use crate::src::common::operation::Operation;
use crate::src::copies::base::small_vector::INLINE_SIZE_2;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::{
    Isolate, StackLimitCheck, assign_return_failure_on_exception, assign_return_failure_on_exception_2,
    assign_return_failure_on_exception_5, assign_return_on_exception, return_result_or_failure_2,
};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory;
use crate::src::numbers::conversions::number_to_uint32;
use crate::src::objects::casting::cast;
use crate::src::objects::dictionary::{BaseNameDictionaryShape, SimpleNameDictionary, SimpleNameDictionaryShape};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::{FeedbackNexus, FeedbackVector};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_object::{HeapObject, is_cons_string, is_internalized_string_heap_object, is_string};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode, comparison_result_to_bool};
use crate::src::objects::oddball_predicates::is_undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    CaptureState, ConsString, FlatContent, InternalizedString, SeqOneByteString, SeqTwoByteString, String, StringMatch,
};
use crate::src::objects::string_table::ShortStringCache;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::MaybeObject;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::string_builder::{
    string_builder_concat_helper, string_builder_concat_helper_u16, string_builder_concat_length,
};
use crate::src::strings::unicode::Utf16;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::objects::heap_object::is_context_heap_object, src::objects::heap_object::is_internalized_string,
    src::objects::objects::ComparisonResult,
};

pub unsafe fn runtime_get_substitution(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_substitution_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_substitution_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    let matched = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let subject = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(1));
    let position = args.smi_value_at(2);
    let replacement = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(3));
    let start_index = args.smi_value_at(4);
    // A simple match without captures.
    let prefix = isolate.factory().new_sub_string_direct_handle(subject, 0, position as u32);
    let suffix = isolate.factory().new_sub_string_direct_handle(
        subject,
        (position as u32).wrapping_add(matched.length()),
        subject.length(),
    );
    let mut match_ = SimpleMatch::new(matched, prefix, suffix);
    return_result_or_failure_2!(
        isolate,
        String::get_substitution(isolate, match_.p().cast(), replacement, start_index as u32)
    );
}

/// A simple match without captures.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleMatch {
    pub base: StringMatch,
    pub match_: DirectHandle<String>,
    pub prefix: DirectHandle<String>,
    pub suffix: DirectHandle<String>,
}

rt::derives!(SimpleMatch, base: StringMatch);

impl SimpleMatch {
    #[inline]
    pub unsafe fn destroy(&self) { StringMatch::destroy(self); }

    #[inline]
    pub unsafe fn new(
        match_: DirectHandle<String>,
        prefix: DirectHandle<String>,
        suffix: DirectHandle<String>,
    ) -> Self {
        let mut this = Self { base: StringMatch::new(), match_, prefix, suffix };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SIMPLE_MATCH_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_match(&self) -> DirectHandle<String> { self.match_ }

    #[inline]
    pub unsafe fn get_prefix(&self) -> DirectHandle<String> { self.prefix }

    #[inline]
    pub unsafe fn get_suffix(&self) -> DirectHandle<String> { self.suffix }

    #[inline]
    pub unsafe fn capture_count(&self) -> i32 { 0 }

    #[inline]
    pub unsafe fn has_named_captures(&self) -> bool { false }

    #[inline]
    pub unsafe fn get_capture(&self, i: i32, capture_exists: Ptr<bool>) -> MaybeDirectHandle<String> {
        *capture_exists.m() = false;
        // Return arbitrary string handle.
        MaybeDirectHandle::from_direct_handle(self.match_)
    }

    #[inline]
    pub unsafe fn get_named_capture(
        &self,
        name: DirectHandle<String>,
        state: Ptr<CaptureState>,
    ) -> MaybeDirectHandle<String> {
        unreachable!()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleMatchVtable {
    pub get_match: unsafe fn(*mut SimpleMatch) -> DirectHandle<String>,
    pub get_prefix: unsafe fn(*mut SimpleMatch) -> DirectHandle<String>,
    pub get_suffix: unsafe fn(*mut SimpleMatch) -> DirectHandle<String>,
    pub capture_count: unsafe fn(*mut SimpleMatch) -> i32,
    pub has_named_captures: unsafe fn(*mut SimpleMatch) -> bool,
    pub get_capture: unsafe fn(*mut SimpleMatch, i32, *mut bool) -> MaybeDirectHandle<String>,
    pub get_named_capture: unsafe fn(*mut SimpleMatch, usize, *mut CaptureState) -> MaybeDirectHandle<String>,
    pub destroy: unsafe fn(*mut SimpleMatch),
    pub delete: unsafe fn(*mut SimpleMatch),
}

pub static SIMPLE_MATCH_VTABLE: rt::Const<(rt::VTable<SimpleMatchVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimpleMatchVtable {
        get_match: |p0| unsafe { (*p0).get_match() },
        get_prefix: |p0| unsafe { (*p0).get_prefix() },
        get_suffix: |p0| unsafe { (*p0).get_suffix() },
        capture_count: |p0| unsafe { (*p0).capture_count() },
        has_named_captures: |p0| unsafe { (*p0).has_named_captures() },
        get_capture: |p0, p1, p2| unsafe { (*p0).get_capture(p1, Ptr::new(p2)) },
        get_named_capture: |p0, p1, p2| unsafe { (*p0).get_named_capture(rt::same_bytes(p1), Ptr::new(p2)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

/// This may return an empty MaybeDirectHandle if an exception is thrown or
/// we abort due to reaching the recursion limit.
pub unsafe fn string_replace_one_char_with_string(
    isolate: Ptr<Isolate>,
    subject: DirectHandle<String>,
    search: DirectHandle<String>,
    replace: DirectHandle<String>,
    found: Ptr<bool>,
    mut recursion_limit: i32,
) -> MaybeDirectHandle<String> {
    let stack_limit_check = StackLimitCheck::new(isolate);
    if stack_limit_check.has_overflowed() || recursion_limit == 0 {
        return MaybeDirectHandle::new();
    }
    recursion_limit = recursion_limit.wrapping_sub(1);
    if is_cons_string(subject.deref().base) {
        let cons = cast::<ConsString, String, _, Tagged<ConsString>>(subject.deref());
        let first = <DirectHandle<String>>::with_object(cons.first(), isolate);
        let second = <DirectHandle<String>>::with_object(cons.second(), isolate);
        let mut new_first = <DirectHandle<String>>::new();
        if !string_replace_one_char_with_string(isolate, first, search, replace, found, recursion_limit)
            .to_handle(new_first.p())
        {
            return MaybeDirectHandle::new();
        }
        if *found {
            return isolate.factory().new_cons_string_left_direct_handle(new_first, second, AllocationType::Young);
        }
        let mut new_second = <DirectHandle<String>>::new();
        if !string_replace_one_char_with_string(isolate, second, search, replace, found, recursion_limit)
            .to_handle(new_second.p())
        {
            return MaybeDirectHandle::new();
        }
        if *found {
            return isolate.factory().new_cons_string_left_direct_handle(first, new_second, AllocationType::Young);
        }
        MaybeDirectHandle::from_direct_handle(subject)
    } else {
        let index = String::index_of_string(isolate, subject, search, 0);
        if index == -1 {
            return MaybeDirectHandle::from_direct_handle(subject);
        }
        *found.m() = true;
        let first = isolate.factory().new_sub_string_direct_handle(subject, 0, index as u32);
        let mut cons1 = <DirectHandle<String>>::new();
        assign_return_on_exception!(
            cons1.p(),
            isolate.factory().new_cons_string_left_direct_handle(first, replace, AllocationType::Young)
        );
        let second =
            isolate.factory().new_sub_string_direct_handle(subject, index.wrapping_add(1) as u32, subject.length());
        isolate.factory().new_cons_string_left_direct_handle(cons1, second, AllocationType::Young)
    }
}

pub unsafe fn runtime_string_replace_one_char_with_string(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_replace_one_char_with_string_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_replace_one_char_with_string_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let mut subject = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let search = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(1));
    let replace = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(2));
    // If the cons string tree is too deep, we simply abort the recursion and
    // retry with a flattened subject string.
    let recursion_limit: i32 = 0x1000;
    let mut found = false;
    let mut result = <DirectHandle<String>>::new();
    if string_replace_one_char_with_string(isolate, subject, search, replace, found.p(), recursion_limit)
        .to_handle(result.p())
    {
        return TaggedObject::from_tagged_impl(result.deref().base.base);
    }
    if isolate.has_exception() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    subject = String::flatten_isolate_string_direct_handle(isolate, subject, AllocationType::Young);
    if string_replace_one_char_with_string(isolate, subject, search, replace, found.p(), recursion_limit)
        .to_handle(result.p())
    {
        return TaggedObject::from_tagged_impl(result.deref().base.base);
    }
    if isolate.has_exception() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // In case of empty handle and no exception we have stack overflow.
    isolate.stack_overflow()
}

pub unsafe fn runtime_string_last_index_of(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_last_index_of_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_last_index_of_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    String::last_index_of(
        isolate,
        DirectHandle::from_handle(args.at::<Object, Handle<Object>>(0)),
        DirectHandle::from_handle(args.at::<Object, Handle<Object>>(1)),
        DirectHandle::from_handle_undefined(isolate.factory().undefined_value()),
    )
}

pub unsafe fn runtime_string_substring(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_substring_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_substring_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let string = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let start = args.smi_value_at(1);
    let end = args.smi_value_at(2);
    rt::dcheck!(0 <= start);
    rt::dcheck!(start <= end);
    // DCHECK_LE(end, string->length());
    TaggedObject::from_tagged_impl(
        isolate.factory().new_sub_string_direct_handle(string, start as u32, end as u32).deref().base.base,
    )
}

pub unsafe fn runtime_string_add(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_add_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_add_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let str1 = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let str2 = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(1));
    return_result_or_failure_2!(
        isolate,
        isolate.factory().new_cons_string_left_direct_handle(str1, str2, AllocationType::Young)
    );
}

pub unsafe fn string_add_string_constant_internalize(
    isolate: Ptr<Isolate>,
    mut lhs: DirectHandle<Object, Handle<Object>>,
    mut rhs: DirectHandle<Object, Handle<Object>>,
    maybe_feedback_vector: Handle_2<HeapObject>,
    slot_index: i32,
    as_variant: AddStringConstantAndInternalizeVariant,
) -> TaggedObject {
    let lhs_is_string_constant = matches!(as_variant, AddStringConstantAndInternalizeVariant::LhsIsStringConstant);
    let const_str_operand = *if lhs_is_string_constant { lhs.p() } else { rhs.p() };
    let mut other_operand = *if lhs_is_string_constant { rhs.p() } else { lhs.p() };
    rt::dcheck!(is_internalized_string(const_str_operand.deref_object()));
    let mut other_operand_string = <DirectHandle<String>>::new();
    if is_string(other_operand.deref_object()) {
        other_operand_string = cast::<String, Object, _, DirectHandle<String>>(other_operand);
    } else {
        // According to spec we first have to do to_primitive and only then
        // ToString.
        // https://tc39.es/ecma262/#sec-applystringornumericbinaryoperator
        assign_return_failure_on_exception_5!(
            isolate,
            other_operand.p(),
            Object::to_primitive_object_direct_handle(isolate, other_operand, ToPrimitiveHint::Default)
        );
        assign_return_failure_on_exception!(
            isolate,
            other_operand_string.p(),
            Object::to_string_object_direct_handle(isolate, other_operand)
        );
    }
    let f = isolate.factory();
    let other_operand_internalize: DirectHandle<String> =
        if is_internalized_string_heap_object(other_operand_string.deref().base) {
            <DirectHandle<String>>::from_direct_handle_internalized_string(cast::<InternalizedString, String, _, _>(
                other_operand_string,
            ))
        } else {
            f.internalize_string_direct_handle_string(other_operand_string)
        };
    let lhs_internalize: DirectHandle<String> = if lhs_is_string_constant {
        cast::<String, Object, _, DirectHandle<String>>(const_str_operand)
    } else {
        cast::<String, String, _, DirectHandle<String>>(other_operand_internalize)
    };
    let rhs_internalize: DirectHandle<String> = if lhs_is_string_constant {
        cast::<String, String, _, DirectHandle<String>>(other_operand_internalize)
    } else {
        cast::<String, Object, _, DirectHandle<String>>(const_str_operand)
    };
    if is_undefined(maybe_feedback_vector.deref_heap_object()) {
        let mut cons = <DirectHandle<String>>::new();
        assign_return_failure_on_exception!(
            isolate,
            cons.p(),
            f.new_cons_string_left_direct_handle(lhs_internalize, rhs_internalize, AllocationType::Young)
        );
        return TaggedObject::from_tagged_impl(f.internalize_string_direct_handle_string(cons).deref().base.base);
    }
    let feedback_vector = cast::<FeedbackVector, HeapObject, _, Handle_2<FeedbackVector>>(maybe_feedback_vector);
    // The cache is stored in the extra slot of the feedback slot group.
    let slot = FeedbackVector::to_slot(slot_index as isize);
    // DCHECK_LT(slot.with_offset(ADD_STRING_CONSTANT_INTERNALIZE_CACHE_SLOT_OFFSET).to_int(),
    //     feedback_vector->length().value());
    rt::local!(nexus = FeedbackNexus::construct(isolate, feedback_vector, slot));
    let cache_obj =
        Handle::<Object>::with_object_object(cast::<Object, MaybeObject, _, _>(nexus.get_feedback_extra()), isolate);
    let cache: Handle_2<SimpleNameDictionary>;
    if cache_obj.deref_object().eq(ReadOnlyRoots::from_isolate(isolate).uninitialized_symbol().base.base.base) {
        cache = HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::make(
            isolate,
            1,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        );
        nexus.configure_string_add_internalize_cache(cache.deref());
    } else {
        cache = cast::<SimpleNameDictionary, Object, _, Handle_2<SimpleNameDictionary>>(cache_obj);
    }
    let entry = cache.find_entry::<Isolate, DirectHandle<Name>, { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ELEMENTS_START_INDEX }, { SimpleNameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }, BaseNameDictionaryShape, BaseNameDictionaryShape>(isolate, <DirectHandle<Name>>::from_direct_handle(other_operand_internalize));
    if entry.is_found() {
        let result = cache.value_at(entry);
        rt::dcheck!(is_internalized_string(result));
        return result;
    }
    let mut cons = <DirectHandle<String>>::new();
    assign_return_failure_on_exception!(
        isolate,
        cons.p(),
        f.new_cons_string_left_direct_handle(lhs_internalize, rhs_internalize, AllocationType::Young)
    );
    let internalized = f.internalize_string_direct_handle_string(cons);
    let new_cache = SimpleNameDictionary::set(
        isolate,
        cache,
        DirectHandle::from_direct_handle(other_operand_internalize),
        DirectHandle::from_direct_handle(internalized),
    );
    if new_cache.deref().base.base.ne(cache.deref().base.base) {
        nexus.configure_string_add_internalize_cache(new_cache.deref());
    }
    TaggedObject::from_tagged_impl(internalized.deref().base.base)
}

pub unsafe fn runtime_string_add_lhs_is_string_constant_internalize(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_add_lhs_is_string_constant_internalize_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_add_lhs_is_string_constant_internalize_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let lhs = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let rhs = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let maybe_feedback_vector = args.at::<HeapObject, Handle_2<HeapObject>>(2);
    let slot_index = args.tagged_index_value_at(3);
    string_add_string_constant_internalize(
        isolate,
        DirectHandle::from_direct_handle(lhs),
        rhs,
        maybe_feedback_vector,
        slot_index,
        AddStringConstantAndInternalizeVariant::LhsIsStringConstant,
    )
}

pub unsafe fn runtime_string_add_rhs_is_string_constant_internalize(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_add_rhs_is_string_constant_internalize_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_add_rhs_is_string_constant_internalize_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let lhs = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let rhs = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(1));
    let maybe_feedback_vector = args.at::<HeapObject, Handle_2<HeapObject>>(2);
    let slot_index = args.tagged_index_value_at(3);
    string_add_string_constant_internalize(
        isolate,
        lhs,
        DirectHandle::from_direct_handle(rhs),
        maybe_feedback_vector,
        slot_index,
        AddStringConstantAndInternalizeVariant::RhsIsStringConstant,
    )
}

pub unsafe fn runtime_internalize_string(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_internalize_string_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_internalize_string_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _handles = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let string = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let result = isolate.string_table().lookup_string(isolate, string);
    ShortStringCache::add(isolate, result.deref());
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

pub unsafe fn runtime_string_char_code_at(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_char_code_at_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_char_code_at_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let mut subject = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let i = number_to_uint32(args.index(1));
    // Flatten the string.  If someone wants to get a char at an index
    // in a cons string, it is likely that more indices will be
    // accessed.
    subject = String::flatten_isolate_string_direct_handle(isolate, subject, AllocationType::Young);
    if i >= subject.length() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_value().base.base.base);
    }
    TaggedObject::from_tagged_impl(Smi::from_int(subject.get(i) as i32).base)
}

pub unsafe fn runtime_string_code_point_at(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_code_point_at_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_code_point_at_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let mut subject = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let i = number_to_uint32(args.index(1));
    // Flatten the string.  If someone wants to get a char at an index
    // in a cons string, it is likely that more indices will be
    // accessed.
    subject = String::flatten_isolate_string_direct_handle(isolate, subject, AllocationType::Young);
    if i >= subject.length() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_value().base.base.base);
    }
    let first_code_point = subject.get(i) as i32;
    if (first_code_point & 0xFC00) != 0xD800 {
        return TaggedObject::from_tagged_impl(Smi::from_int(first_code_point).base);
    }
    if i + 1 >= subject.length() {
        return TaggedObject::from_tagged_impl(Smi::from_int(first_code_point).base);
    }
    let second_code_point = subject.get(i + 1) as i32;
    if (second_code_point & 0xFC00) != 0xDC00 {
        return TaggedObject::from_tagged_impl(Smi::from_int(first_code_point).base);
    }
    let surrogate_offset: i32 = 0x10000 - (0xD800 << 10) - 0xDC00;
    TaggedObject::from_tagged_impl(
        Smi::from_int((first_code_point << 10) + (second_code_point + surrogate_offset)).base,
    )
}

pub unsafe fn runtime_string_builder_concat(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_builder_concat_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_builder_concat_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let array = <DirectHandle<FixedArray>>::from_handle(args.at::<FixedArray, Handle_2<FixedArray>>(0));
    let array_length = args.smi_value_at(1);
    rt::dcheck!(array_length >= 0);
    let special = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(2));
    // This assumption is used by the slice encoding in one or two smis.
    rt::dcheck!(Smi::MAX_VALUE as u32 >= String::MAX_LENGTH);
    let special_length = special.length() as i32;
    let mut one_byte = special.is_one_byte_representation();
    let fixed_array = array.deref();
    if array_length == 0 {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).empty_string().base.base.base);
    } else if array_length == 1 {
        let first = fixed_array.get(0);
        if is_string(first) {
            return first;
        }
    }
    let length = string_builder_concat_length(special_length, fixed_array, array_length, one_byte.p());
    if length == -1 {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(isolate).illegal_argument_string().base.base.base,
            ),
            Ptr::null(),
            false,
        );
    }
    if length == 0 {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).empty_string().base.base.base);
    }
    if one_byte {
        let mut answer = <DirectHandle<SeqOneByteString>>::new();
        assign_return_failure_on_exception_2!(
            isolate,
            answer.p(),
            isolate.factory().new_raw_one_byte_string(length as u32, AllocationType::Young, AllocationHint::new())
        );
        let no_gc = DisallowGarbageCollection::new();
        string_builder_concat_helper(
            special.deref(),
            answer.get_chars(no_gc).raw(),
            array.deref(),
            array_length as u32,
        );
        TaggedObject::from_tagged_impl(answer.deref().base.base)
    } else {
        let mut answer = <DirectHandle<SeqTwoByteString>>::new();
        assign_return_failure_on_exception_2!(
            isolate,
            answer.p(),
            isolate.factory().new_raw_two_byte_string(length as u32, AllocationType::Young, AllocationHint::new())
        );
        let no_gc = DisallowGarbageCollection::new();
        string_builder_concat_helper_u16(special.deref(), answer.get_chars(no_gc), array.deref(), array_length as u32);
        TaggedObject::from_tagged_impl(answer.deref().base.base)
    }
}

/// Converts a String to JSArray.
/// For example, "foo" => ["f", "o", "o"].
pub unsafe fn runtime_string_to_array(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // Converts a String to JSArray.
    // For example, "foo" => ["f", "o", "o"].
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_to_array_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_to_array_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let mut s = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let limit = number_to_uint32(args.index(1));
    s = String::flatten_isolate_string_direct_handle(isolate, s, AllocationType::Young);
    let length = s.length().min(limit) as i32;
    let elements = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
        length as u32,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let mut elements_are_initialized = false;
    if s.is_flat() && s.is_one_byte_representation() {
        let no_gc = DisallowGarbageCollection::new();
        rt::local!(FlatContent, mut content = s.get_flat_content(no_gc.p()));
        // Use pre-initialized single characters to initialize all the elements.
        // This can be false if the string is sliced from an externalized
        // two-byte string that has only one-byte chars, in that case we will do
        // a lookup_single_character_string_from_code for each of the characters.
        if content.is_one_byte() {
            let chars = content.to_one_byte_vector();
            let roots = ReadOnlyRoots::from_isolate(isolate);
            for i in 0..length {
                let value =
                    Tagged::from_tagged_read_only(roots.single_character_string(*chars.index(i as usize) as i32));
                // DCHECK(ReadOnlyHeap::Contains(Cast<HeapObject>(value)));
                // The single-character strings are in RO space so it should
                // be safe to skip the write barriers.
                elements.set_value(
                    i as u32,
                    TaggedObject::from_tagged_impl(value.base.base),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
            }
            elements_are_initialized = true;
        }
    }
    if !elements_are_initialized {
        for i in 0..length {
            let str_ = DirectHandle::<Object, Handle<Object>>::from_handle_string(
                isolate.factory().lookup_single_character_string_from_code(s.get(i as u32)),
            );
            elements.set_value(i as u32, str_.deref_object(), DEFAULT_MODE);
        }
    }
    TaggedObject::from_tagged_impl(
        isolate
            .factory()
            .new_js_array_with_elements(
                DirectHandle::from_direct_handle_fixed_array(elements),
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            )
            .deref()
            .base
            .base,
    )
}

pub unsafe fn runtime_string_less_than(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_less_than_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_less_than_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let x = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let y = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(1));
    let result = String::compare(isolate, x, y);
    rt::dcheck!(!matches!(result, ComparisonResult::Undefined));
    TaggedObject::from_tagged_impl(
        isolate.heap_mut().to_boolean(comparison_result_to_bool(Operation::LessThan, result)).base.base,
    )
}

pub unsafe fn runtime_string_less_than_or_equal(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_less_than_or_equal_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_less_than_or_equal_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let x = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let y = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(1));
    let result = String::compare(isolate, x, y);
    rt::dcheck!(!matches!(result, ComparisonResult::Undefined));
    TaggedObject::from_tagged_impl(
        isolate.heap_mut().to_boolean(comparison_result_to_bool(Operation::LessThanOrEqual, result)).base.base,
    )
}

pub unsafe fn runtime_string_greater_than(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_greater_than_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_greater_than_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let x = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let y = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(1));
    let result = String::compare(isolate, x, y);
    rt::dcheck!(!matches!(result, ComparisonResult::Undefined));
    TaggedObject::from_tagged_impl(
        isolate.heap_mut().to_boolean(comparison_result_to_bool(Operation::GreaterThan, result)).base.base,
    )
}

pub unsafe fn runtime_string_greater_than_or_equal(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_greater_than_or_equal_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_greater_than_or_equal_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let x = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let y = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(1));
    let result = String::compare(isolate, x, y);
    rt::dcheck!(!matches!(result, ComparisonResult::Undefined));
    TaggedObject::from_tagged_impl(
        isolate.heap_mut().to_boolean(comparison_result_to_bool(Operation::GreaterThanOrEqual, result)).base.base,
    )
}

pub unsafe fn runtime_string_equal(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_equal_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_equal_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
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
    let x = <DirectHandle<String>>::with_object(args.at::<String, Handle_2<String>>(0).deref(), isolate);
    let y = <DirectHandle<String>>::with_object(args.at::<String, Handle_2<String>>(1).deref(), isolate);
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(String::equals_isolate(isolate, x, y)).base.base)
}

pub unsafe fn runtime_string_compare(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_compare_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_compare_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK_EQ(2, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let lhs = <DirectHandle<String>>::with_object(cast::<String, Object, _, Tagged<String>>(args.index(0)), isolate);
    let rhs = <DirectHandle<String>>::with_object(cast::<String, Object, _, Tagged<String>>(args.index(1)), isolate);
    let result = String::compare(isolate, lhs, rhs);
    rt::dcheck!(!matches!(result, ComparisonResult::Undefined));
    TaggedObject::from_tagged_impl(Smi::from_int(result as i32).base)
}

pub unsafe fn runtime_flatten_string(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_flatten_string_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_flatten_string_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let str_ = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    TaggedObject::from_tagged_impl(
        String::flatten_isolate_string_direct_handle(isolate, str_, AllocationType::Young).deref().base.base,
    )
}

pub unsafe fn runtime_string_max_length(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_max_length_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_max_length_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    TaggedObject::from_tagged_impl(Smi::from_int(String::MAX_LENGTH as i32).base)
}

pub unsafe fn copy_escaped_raw<Char: Copy>(
    dst: Ptr<Char>,
    src: Ptr<Char>,
    src_length: i32,
    indices: Ptr<SmallVector<i32, 2>>,
    no_gc: DisallowGarbageCollection,
) where
    *mut Char: factory::CopyChars<Char> + CopyChars,
{
    let replacement_length: usize = 6;
    let mut prev_index: i32 = -1; // Start at -1 to avoid special-casing the first match.
    let mut dst_index: i32 = 0;
    for index in rt::values(indices.begin(), indices.end()) {
        let slice_start = prev_index.wrapping_add(1);
        let slice_end = index;
        if slice_end > slice_start {
            let slice_length = slice_end.wrapping_sub(slice_start);
            <*mut Char as factory::CopyChars<Char>>::copy_chars(
                dst.offset(dst_index as isize).raw(),
                src.offset(slice_start as isize).raw(),
                slice_length as usize,
            );
            dst_index = dst_index.wrapping_add(slice_length);
        }
        <*mut Char as CopyChars>::copy_chars(
            dst.offset(dst_index as isize).raw(),
            RUNTIME_STRING_ESCAPE_QUOTES_IMPL_REPLACEMENT.p().raw() as *const i8,
            replacement_length,
        );
        dst_index = dst_index.wrapping_add(replacement_length as i32);
        prev_index = index;
    }
    if prev_index < src_length.wrapping_sub(1) {
        let remaining_length = src_length.wrapping_sub(prev_index).wrapping_sub(1);
        <*mut Char as factory::CopyChars<Char>>::copy_chars(
            dst.offset(dst_index as isize).raw(),
            src.offset(prev_index as isize).add(1).raw(),
            remaining_length as usize,
        );
    }
}

pub trait CopyChars: Sized {
    unsafe fn copy_chars(dst: Self, src: *const i8, count: usize);
}

pub unsafe fn runtime_string_escape_quotes(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_escape_quotes_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_escape_quotes_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let mut string = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    // Equivalent to global replacement `string.replace(/"/g, "&quot")`, but this
    // does not modify any global state (e.g. the regexp match info).

    let string_length = string.length() as i32;
    let quotes =
        <DirectHandle<String>>::from_handle(isolate.factory().lookup_single_character_string_from_code(b'"' as u16));
    string = String::flatten_isolate_string_direct_handle(isolate, string, AllocationType::Young);
    let mut quote_index = String::index_of_string(isolate, string, quotes, 0);
    // No quotes, nothing to do.
    if quote_index == -1 {
        return TaggedObject::from_tagged_impl(string.deref().base.base);
    }
    // Find all quotes.
    rt::object!(SmallVector<i32, 2>, indices = <SmallVector<i32, 2>>::construct_with_init::<{ INLINE_SIZE_2 }>(initializer_list::of(&[quote_index]), rt::zeroed!(allocator<i32>)));
    while quote_index.wrapping_add(1) < string_length {
        quote_index = String::index_of_string(isolate, string, quotes, quote_index.wrapping_add(1) as u32);
        if quote_index == -1 {
            break;
        }
        indices.emplace_back(quote_index.p());
    }
    // original '"'
    let replace_length_factor: usize = 5;
    let result_length = (string_length as usize)
        .wrapping_add((indices.size() as u32 as usize).wrapping_mul(replace_length_factor))
        as u32;
    let is_one_byte = String::is_one_byte_representation_underneath(string.deref());
    let mut result = <DirectHandle<String>>::new();
    if is_one_byte {
        if !isolate
            .factory()
            .new_raw_one_byte_string(result_length, AllocationType::Young, AllocationHint::new())
            .to_direct_handle_seq_one_byte_string(result.p())
        {
            rt::dcheck!(isolate.has_exception());
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    } else if !isolate
        .factory()
        .new_raw_two_byte_string(result_length, AllocationType::Young, AllocationHint::new())
        .to_direct_handle_seq_two_byte_string(result.p())
    {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let no_gc = DisallowGarbageCollection::new();
    rt::local!(FlatContent, mut flat_string = string.get_flat_content(no_gc.p()));
    if is_one_byte {
        let string_vec = flat_string.to_one_byte_vector();
        let dst = cast::<SeqOneByteString, String, _, DirectHandle<SeqOneByteString>>(result).get_chars(no_gc);
        copy_escaped_raw(dst, string_vec.data(), string_vec.length(), indices, no_gc);
    } else {
        let string_vec = flat_string.to_uc16_vector();
        let dst = cast::<SeqTwoByteString, String, _, DirectHandle<SeqTwoByteString>>(result).get_chars(no_gc);
        copy_escaped_raw(dst, string_vec.data(), string_vec.length(), indices, no_gc);
    }
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

pub static RUNTIME_STRING_ESCAPE_QUOTES_IMPL_REPLACEMENT: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"&quot;"));

pub unsafe fn runtime_string_is_well_formed(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_is_well_formed_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_is_well_formed_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let string = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    TaggedObject::from_tagged_impl(
        isolate.heap_mut().to_boolean(String::is_well_formed_unicode(isolate, string)).base.base,
    )
}

pub unsafe fn runtime_string_to_well_formed(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_to_well_formed_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_to_well_formed_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let source = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    if String::is_well_formed_unicode(isolate, source) {
        return TaggedObject::from_tagged_impl(source.deref().base.base);
    }
    // String::is_well_formed_unicode would have returned true above otherwise.
    // DCHECK(!String::is_one_byte_representation_underneath(*source));
    let length = source.length() as i32;
    let dest = <DirectHandle<SeqTwoByteString>>::from_handle(
        isolate
            .factory()
            .new_raw_two_byte_string(length as u32, AllocationType::Young, AllocationHint::new())
            .to_handle_checked(),
    );
    let no_gc = DisallowGarbageCollection::new();
    rt::local!(FlatContent, mut source_contents = source.get_flat_content(no_gc.p()));
    rt::dcheck!(source_contents.is_flat());
    let source_data = source_contents.to_uc16_vector().begin();
    let dest_data = dest.get_chars(no_gc);
    Utf16::replace_unpaired_surrogates(source_data, dest_data, length as usize);
    TaggedObject::from_tagged_impl(dest.deref().base.base)
}
