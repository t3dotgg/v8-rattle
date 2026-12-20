// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-strings.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::src::base::logging::unreachable;
use crate::src::base::small_vector::SmallVector;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{
    AddStringConstantAndInternalizeVariant, AllocationHint, AllocationType, ArgumentsType, MinimumCapacity,
    ToPrimitiveHint,
};
use crate::src::common::operation::Operation;
use crate::src::copies::base::small_vector::INLINE_SIZE_2;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::{
    Isolate, StackLimitCheck, assign_return_failure_on_exception, assign_return_failure_on_exception_2,
    assign_return_on_exception_4, return_result_or_failure_2,
};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::numbers::conversions::number_to_uint32;
use crate::src::objects::casting::cast;
use crate::src::objects::dictionary::{
    BaseNameDictionaryShape, Dictionary, SimpleNameDictionary, SimpleNameDictionaryShape,
};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::{FeedbackNexus, FeedbackVector};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_object::{HeapObject, is_cons_string, is_internalized_string_heap_object, is_string};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode, comparison_result_to_bool};
use crate::src::objects::oddball_predicates::is_undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    CaptureState, ConsString, FlatContent, InternalizedString, SeqOneByteString, SeqTwoByteString, String, StringMatch,
};
use crate::src::objects::tagged::{Tagged, TaggedMaybeObject, TaggedObject};
use crate::src::objects::union::UnionHeapObject;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::string_builder::{
    string_builder_concat_helper, string_builder_concat_helper_u16, string_builder_concat_length,
};
use crate::src::strings::unicode::Utf16;
use crate::src::utils::memcopy::{CopyChars, CopyChars_2};

pub unsafe fn runtime_get_substitution(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_get_substitution_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_substitution_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let matched = DirectHandle::<String>::from_handle(args.at::<String>(0));
    let subject = DirectHandle::<String>::from_handle(args.at::<String>(1));
    let position = args.smi_value_at(2);
    let replacement = DirectHandle::<String>::from_handle(args.at::<String>(3));
    let start_index = args.smi_value_at(4);
    // A simple match without captures.
    let prefix = Factory::new_sub_string_direct_handle(Isolate::factory(isolate), subject, 0, position as u32);
    let suffix = Factory::new_sub_string_direct_handle(
        Isolate::factory(isolate),
        subject,
        (position as u32).wrapping_add(String::length(matched.arrow().arrow().arrow())),
        String::length(subject.arrow().arrow().arrow()),
    );
    let mut match_ = SimpleMatch::new(matched, prefix, suffix);
    return_result_or_failure_2!(
        String::get_substitution(isolate, &raw mut match_ as *mut StringMatch, replacement, start_index as u32),
        isolate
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

impl SimpleMatch {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringMatch::destroy(this as *mut StringMatch); }

    #[inline]
    pub unsafe fn new(
        match_: DirectHandle<String>,
        prefix: DirectHandle<String>,
        suffix: DirectHandle<String>,
    ) -> Self {
        let mut this = Self { base: StringMatch::new(), match_, prefix, suffix };
        *(&raw mut this as *mut *const rt::Table) = &raw const SIMPLE_MATCH_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn get_match(this: *mut Self) -> DirectHandle<String> { (*this).match_ }

    #[inline]
    pub unsafe fn get_prefix(this: *mut Self) -> DirectHandle<String> { (*this).prefix }

    #[inline]
    pub unsafe fn get_suffix(this: *mut Self) -> DirectHandle<String> { (*this).suffix }

    #[inline]
    pub unsafe fn capture_count(this: *mut Self) -> i32 { 0 }

    #[inline]
    pub unsafe fn has_named_captures(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn get_capture(this: *mut Self, i: i32, capture_exists: *mut bool) -> MaybeDirectHandle<String> {
        *capture_exists = false;
        // Return arbitrary string handle.
        MaybeDirectHandle::from_direct_handle((*this).match_)
    }

    #[inline]
    pub unsafe fn get_named_capture(
        this: *mut Self,
        name: DirectHandle<String>,
        state: *mut CaptureState,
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
    type_info: std::ptr::null(),
    slots: SimpleMatchVtable {
        get_match: SimpleMatch::get_match,
        get_prefix: SimpleMatch::get_prefix,
        get_suffix: SimpleMatch::get_suffix,
        capture_count: SimpleMatch::capture_count,
        has_named_captures: SimpleMatch::has_named_captures,
        get_capture: SimpleMatch::get_capture,
        get_named_capture: |p0, p1, p2| unsafe { SimpleMatch::get_named_capture(p0, rt::same_bytes(p1), p2) },
        destroy: SimpleMatch::destroy,
        delete: |p0| unsafe {
            SimpleMatch::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

/// This may return an empty MaybeDirectHandle if an exception is thrown or
/// we abort due to reaching the recursion limit.
pub unsafe fn string_replace_one_char_with_string(
    isolate: *mut Isolate,
    subject: DirectHandle<String>,
    search: DirectHandle<String>,
    replace: DirectHandle<String>,
    found: *mut bool,
    mut recursion_limit: i32,
) -> MaybeDirectHandle<String> {
    let stack_limit_check = StackLimitCheck::new(isolate);
    if stack_limit_check.has_overflowed() || recursion_limit == 0 {
        return MaybeDirectHandle::new();
    }
    recursion_limit = recursion_limit.wrapping_sub(1);
    if is_cons_string(subject.deref().base) {
        let cons = cast::<Tagged<String>, Tagged<ConsString>, ConsString, String>(subject.deref());
        let first = DirectHandle::<String>::with_object(ConsString::first(cons.arrow()), isolate);
        let second = DirectHandle::<String>::with_object(ConsString::second(cons.arrow()), isolate);
        let mut new_first = DirectHandle::<String>::new();
        if !string_replace_one_char_with_string(isolate, first, search, replace, found, recursion_limit)
            .to_handle(&raw mut new_first)
        {
            return MaybeDirectHandle::new();
        }
        if *found {
            return FactoryBase::<Factory>::new_cons_string_left_direct_handle(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                new_first,
                second,
                AllocationType::Young,
            );
        }
        let mut new_second = DirectHandle::<String>::new();
        if !string_replace_one_char_with_string(isolate, second, search, replace, found, recursion_limit)
            .to_handle(&raw mut new_second)
        {
            return MaybeDirectHandle::new();
        }
        if *found {
            return FactoryBase::<Factory>::new_cons_string_left_direct_handle(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                first,
                new_second,
                AllocationType::Young,
            );
        }
        MaybeDirectHandle::<String>::from_direct_handle(subject)
    } else {
        let index = String::index_of_string(isolate, subject, search, 0);
        if index == -1 {
            return MaybeDirectHandle::from_direct_handle(subject);
        }
        *found = true;
        let first = Factory::new_sub_string_direct_handle(Isolate::factory(isolate), subject, 0, index as u32);
        let mut cons1 = DirectHandle::<String>::new();
        assign_return_on_exception_4!(
            &raw mut cons1,
            FactoryBase::<Factory>::new_cons_string_left_direct_handle(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                first,
                replace,
                AllocationType::Young
            )
        );
        let second = Factory::new_sub_string_direct_handle(
            Isolate::factory(isolate),
            subject,
            index.wrapping_add(1) as u32,
            String::length(subject.arrow().arrow().arrow()),
        );
        FactoryBase::<Factory>::new_cons_string_left_direct_handle(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            cons1,
            second,
            AllocationType::Young,
        )
    }
}

pub unsafe fn runtime_string_replace_one_char_with_string(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_replace_one_char_with_string_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_replace_one_char_with_string_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut subject = DirectHandle::<String>::from_handle(args.at::<String>(0));
    let search = DirectHandle::<String>::from_handle(args.at::<String>(1));
    let replace = DirectHandle::<String>::from_handle(args.at::<String>(2));
    // If the cons string tree is too deep, we simply abort the recursion and
    // retry with a flattened subject string.
    let recursion_limit: i32 = 0x1000;
    let mut found = false;
    let mut result = DirectHandle::<String>::new();
    if string_replace_one_char_with_string(isolate, subject, search, replace, &raw mut found, recursion_limit)
        .to_handle(&raw mut result)
    {
        return TaggedObject::from_tagged_impl(result.deref().base.base);
    }
    if Isolate::has_exception(isolate) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    subject = String::flatten_isolate_string_direct_handle(isolate, subject, AllocationType::Young);
    if string_replace_one_char_with_string(isolate, subject, search, replace, &raw mut found, recursion_limit)
        .to_handle(&raw mut result)
    {
        return TaggedObject::from_tagged_impl(result.deref().base.base);
    }
    if Isolate::has_exception(isolate) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // In case of empty handle and no exception we have stack overflow.
    Isolate::stack_overflow(isolate)
}

pub unsafe fn runtime_string_last_index_of(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_last_index_of_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_last_index_of_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    String::last_index_of(
        isolate,
        DirectHandle::<Object>::from_handle(args.at::<Object>(0)),
        DirectHandle::<Object>::from_handle(args.at::<Object>(1)),
        DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
    )
}

pub unsafe fn runtime_string_substring(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_substring_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_substring_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let string = DirectHandle::<String>::from_handle(args.at::<String>(0));
    let start = args.smi_value_at(1);
    let end = args.smi_value_at(2);
    TaggedObject::from_tagged_impl(
        Factory::new_sub_string_direct_handle(Isolate::factory(isolate), string, start as u32, end as u32)
            .deref()
            .base
            .base,
    )
}

pub unsafe fn runtime_string_add(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_add_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_add_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let str1 = DirectHandle::<String>::from_handle(args.at::<String>(0));
    let str2 = DirectHandle::<String>::from_handle(args.at::<String>(1));
    return_result_or_failure_2!(
        FactoryBase::<Factory>::new_cons_string_left_direct_handle(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            str1,
            str2,
            AllocationType::Young
        ),
        isolate
    );
}

pub unsafe fn string_add_string_constant_internalize(
    isolate: *mut Isolate,
    mut lhs: DirectHandle<Object>,
    mut rhs: DirectHandle<Object>,
    maybe_feedback_vector: Handle<HeapObject>,
    slot_index: i32,
    as_variant: AddStringConstantAndInternalizeVariant,
) -> TaggedObject {
    let lhs_is_string_constant = matches!(as_variant, AddStringConstantAndInternalizeVariant::LhsIsStringConstant);
    let const_str_operand = *if lhs_is_string_constant { &raw mut lhs } else { &raw mut rhs };
    let mut other_operand = *if lhs_is_string_constant { &raw mut rhs } else { &raw mut lhs };
    let mut other_operand_string = DirectHandle::<String>::new();
    if is_string(other_operand.deref_object()) {
        other_operand_string = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(other_operand);
    } else {
        // According to spec we first have to do to_primitive and only then
        // ToString.
        // https://tc39.es/ecma262/#sec-applystringornumericbinaryoperator
        assign_return_failure_on_exception!(
            &raw mut other_operand,
            Object::to_primitive_object_direct_handle(isolate, other_operand, ToPrimitiveHint::Default),
            isolate
        );
        assign_return_failure_on_exception!(
            &raw mut other_operand_string,
            Object::to_string_object_direct_handle(isolate, other_operand),
            isolate
        );
    }
    let f = Isolate::factory(isolate);
    let other_operand_internalize: DirectHandle<String> =
        if is_internalized_string_heap_object(other_operand_string.deref().base) {
            DirectHandle::<String>::from_direct_handle_internalized_string(cast::<
                DirectHandle<String>,
                DirectHandle<InternalizedString>,
                InternalizedString,
                String,
            >(other_operand_string))
        } else {
            Factory::internalize_string_direct_handle_string(f, other_operand_string)
        };
    let lhs_internalize: DirectHandle<String> = if lhs_is_string_constant {
        cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(const_str_operand)
    } else {
        cast::<DirectHandle<String>, DirectHandle<String>, String, String>(other_operand_internalize)
    };
    let rhs_internalize: DirectHandle<String> = if lhs_is_string_constant {
        cast::<DirectHandle<String>, DirectHandle<String>, String, String>(other_operand_internalize)
    } else {
        cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(const_str_operand)
    };
    if is_undefined(maybe_feedback_vector.deref_heap_object()) {
        let mut cons = DirectHandle::<String>::new();
        assign_return_failure_on_exception!(
            &raw mut cons,
            FactoryBase::<Factory>::new_cons_string_left_direct_handle(
                f as *mut FactoryBase<Factory>,
                lhs_internalize,
                rhs_internalize,
                AllocationType::Young
            ),
            isolate
        );
        return TaggedObject::from_tagged_impl(
            Factory::internalize_string_direct_handle_string(f, cons).deref().base.base,
        );
    }
    let feedback_vector =
        cast::<Handle<HeapObject>, Handle<FeedbackVector>, FeedbackVector, HeapObject>(maybe_feedback_vector);
    // The cache is stored in the extra slot of the feedback slot group.
    let slot = FeedbackVector::to_slot(slot_index as isize);
    rt::local!(nexus = FeedbackNexus::construct(isolate, feedback_vector, slot));
    let cache_obj = Handle::<Object>::with_object_object(
        cast::<TaggedMaybeObject, TaggedObject, Object, UnionHeapObject>(FeedbackNexus::get_feedback_extra(nexus)),
        isolate,
    );
    let cache: Handle<SimpleNameDictionary>;
    if cache_obj.deref_object().base.eq(ReadOnlyRoots::from_isolate(isolate).uninitialized_symbol().base.base.base) {
        cache = HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::make(
            isolate,
            1,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        );
        FeedbackNexus::configure_string_add_internalize_cache(nexus, cache.deref());
    } else {
        cache = cast::<Handle<Object>, Handle<SimpleNameDictionary>, SimpleNameDictionary, Object>(cache_obj);
    }
    let entry = HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::find_entry::<
        DirectHandle<Name>,
        { SimpleNameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
        BaseNameDictionaryShape,
        BaseNameDictionaryShape,
    >(
        cache.arrow().arrow() as *mut HashTable<SimpleNameDictionary, SimpleNameDictionaryShape>,
        isolate,
        DirectHandle::<Name>::from_direct_handle(other_operand_internalize),
    );
    if entry.is_found() {
        let result = Dictionary::<SimpleNameDictionary, SimpleNameDictionaryShape>::value_at::<
            { SimpleNameDictionary::ENTRY_VALUE_INDEX },
        >(
            cache.arrow().arrow() as *mut Dictionary<SimpleNameDictionary, SimpleNameDictionaryShape>, entry
        );
        return result;
    }
    let mut cons = DirectHandle::<String>::new();
    assign_return_failure_on_exception!(
        &raw mut cons,
        FactoryBase::<Factory>::new_cons_string_left_direct_handle(
            f as *mut FactoryBase<Factory>,
            lhs_internalize,
            rhs_internalize,
            AllocationType::Young
        ),
        isolate
    );
    let internalized = Factory::internalize_string_direct_handle_string(f, cons);
    let new_cache = SimpleNameDictionary::set(
        isolate,
        cache,
        DirectHandle::<Name>::from_direct_handle(other_operand_internalize),
        DirectHandle::<Object>::from_direct_handle(internalized),
    );
    if new_cache.deref().base.base.ne(cache.deref().base.base) {
        FeedbackNexus::configure_string_add_internalize_cache(nexus, new_cache.deref());
    }
    TaggedObject::from_tagged_impl(internalized.deref().base.base)
}

pub unsafe fn runtime_string_add_lhs_is_string_constant_internalize(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_add_lhs_is_string_constant_internalize_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_add_lhs_is_string_constant_internalize_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let lhs = DirectHandle::<String>::from_handle(args.at::<String>(0));
    let rhs = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    let maybe_feedback_vector = args.at::<HeapObject>(2);
    let slot_index = args.tagged_index_value_at(3);
    string_add_string_constant_internalize(
        isolate,
        DirectHandle::<Object>::from_direct_handle(lhs),
        rhs,
        maybe_feedback_vector,
        slot_index,
        AddStringConstantAndInternalizeVariant::LhsIsStringConstant,
    )
}

pub unsafe fn runtime_string_add_rhs_is_string_constant_internalize(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_add_rhs_is_string_constant_internalize_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_add_rhs_is_string_constant_internalize_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let lhs = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let rhs = DirectHandle::<String>::from_handle(args.at::<String>(1));
    let maybe_feedback_vector = args.at::<HeapObject>(2);
    let slot_index = args.tagged_index_value_at(3);
    string_add_string_constant_internalize(
        isolate,
        lhs,
        DirectHandle::<Object>::from_direct_handle(rhs),
        maybe_feedback_vector,
        slot_index,
        AddStringConstantAndInternalizeVariant::RhsIsStringConstant,
    )
}

pub unsafe fn runtime_internalize_string(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_internalize_string_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_internalize_string_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _handles = rt::scoped(HandleScope::new(isolate));
    let string = DirectHandle::<String>::from_handle(args.at::<String>(0));
    TaggedObject::from_tagged_impl(
        Factory::internalize_string_direct_handle_string(Isolate::factory(isolate), string).deref().base.base,
    )
}

pub unsafe fn runtime_string_char_code_at(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_char_code_at_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_char_code_at_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut subject = DirectHandle::<String>::from_handle(args.at::<String>(0));
    let i = number_to_uint32(args.index(1));
    // Flatten the string.  If someone wants to get a char at an index
    // in a cons string, it is likely that more indices will be
    // accessed.
    subject = String::flatten_isolate_string_direct_handle(isolate, subject, AllocationType::Young);
    if i >= String::length(subject.arrow().arrow().arrow()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_value().base.base.base);
    }
    TaggedObject::from_tagged_impl(Smi::from_int(String::get(subject.arrow().arrow().arrow(), i) as i32).base)
}

pub unsafe fn runtime_string_code_point_at(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_code_point_at_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_code_point_at_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut subject = DirectHandle::<String>::from_handle(args.at::<String>(0));
    let i = number_to_uint32(args.index(1));
    // Flatten the string.  If someone wants to get a char at an index
    // in a cons string, it is likely that more indices will be
    // accessed.
    subject = String::flatten_isolate_string_direct_handle(isolate, subject, AllocationType::Young);
    if i >= String::length(subject.arrow().arrow().arrow()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_value().base.base.base);
    }
    let first_code_point = String::get(subject.arrow().arrow().arrow(), i) as i32;
    if (first_code_point & 0xFC00) != 0xD800 {
        return TaggedObject::from_tagged_impl(Smi::from_int(first_code_point).base);
    }
    if i + 1 >= String::length(subject.arrow().arrow().arrow()) {
        return TaggedObject::from_tagged_impl(Smi::from_int(first_code_point).base);
    }
    let second_code_point = String::get(subject.arrow().arrow().arrow(), i + 1) as i32;
    if (second_code_point & 0xFC00) != 0xDC00 {
        return TaggedObject::from_tagged_impl(Smi::from_int(first_code_point).base);
    }
    let surrogate_offset: i32 = 0x10000 - (0xD800 << 10) - 0xDC00;
    TaggedObject::from_tagged_impl(
        Smi::from_int((first_code_point << 10) + (second_code_point + surrogate_offset)).base,
    )
}

pub unsafe fn runtime_string_builder_concat(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_builder_concat_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_builder_concat_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array = DirectHandle::<FixedArray>::from_handle(args.at::<FixedArray>(0));
    let array_length = args.smi_value_at(1);
    let special = DirectHandle::<String>::from_handle(args.at::<String>(2));
    // This assumption is used by the slice encoding in one or two smis.
    let special_length = String::length(special.arrow().arrow().arrow()) as i32;
    let mut one_byte = String::is_one_byte_representation(special.arrow().arrow().arrow());
    let fixed_array = array.deref();
    if array_length == 0 {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).empty_string().base.base.base);
    } else if array_length == 1 {
        let first = <TaggedArrayBase<FixedArray, Object>>::get(
            fixed_array.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            0,
        );
        if is_string(first) {
            return first;
        }
    }
    let length = string_builder_concat_length(special_length, fixed_array, array_length, &raw mut one_byte);
    if length == -1 {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(isolate).illegal_argument_string().base.base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if length == 0 {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).empty_string().base.base.base);
    }
    if one_byte {
        let mut answer = DirectHandle::<SeqOneByteString>::new();
        assign_return_failure_on_exception_2!(
            &raw mut answer,
            FactoryBase::<Factory>::new_raw_one_byte_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                length as u32,
                AllocationType::Young,
                AllocationHint::new()
            ),
            isolate
        );
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        string_builder_concat_helper(
            special.deref(),
            SeqOneByteString::get_chars(answer.arrow().arrow().arrow(), no_gc),
            array.deref(),
            array_length as u32,
        );
        TaggedObject::from_tagged_impl(answer.deref().base.base)
    } else {
        let mut answer = DirectHandle::<SeqTwoByteString>::new();
        assign_return_failure_on_exception_2!(
            &raw mut answer,
            FactoryBase::<Factory>::new_raw_two_byte_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                length as u32,
                AllocationType::Young,
                AllocationHint::new()
            ),
            isolate
        );
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        string_builder_concat_helper_u16(
            special.deref(),
            SeqTwoByteString::get_chars(answer.arrow().arrow().arrow(), no_gc),
            array.deref(),
            array_length as u32,
        );
        TaggedObject::from_tagged_impl(answer.deref().base.base)
    }
}

/// Converts a String to JSArray.
/// For example, "foo" => ["f", "o", "o"].
pub unsafe fn runtime_string_to_array(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Converts a String to JSArray.
    // For example, "foo" => ["f", "o", "o"].
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_to_array_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_to_array_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut s = DirectHandle::<String>::from_handle(args.at::<String>(0));
    let limit = number_to_uint32(args.index(1));
    s = String::flatten_isolate_string_direct_handle(isolate, s, AllocationType::Young);
    let length = String::length(s.arrow().arrow().arrow()).min(limit) as i32;
    let elements = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        length as u32,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let mut elements_are_initialized = false;
    if String::is_flat(s.arrow().arrow().arrow()) && String::is_one_byte_representation(s.arrow().arrow().arrow()) {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut content = rt::room!(FlatContent);
        String::get_flat_content(&raw mut content, s.arrow().arrow().arrow(), &raw const no_gc);
        // Use pre-initialized single characters to initialize all the elements.
        // This can be false if the string is sliced from an externalized
        // two-byte string that has only one-byte chars, in that case we will do
        // a lookup_single_character_string_from_code for each of the characters.
        if FlatContent::is_one_byte(&raw const content) {
            let chars = FlatContent::to_one_byte_vector(&raw const content);
            let roots = ReadOnlyRoots::from_isolate(isolate);
            for i in 0..length {
                let value = <Tagged<String>>::from_tagged_read_only(
                    roots.single_character_string(*chars.index(i as usize) as i32),
                );
                // The single-character strings are in RO space so it should
                // be safe to skip the write barriers.
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    elements.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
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
            let str_ = DirectHandle::<Object>::from_handle_string(
                FactoryBase::<Factory>::lookup_single_character_string_from_code(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    String::get(s.arrow().arrow().arrow(), i as u32),
                ),
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                elements.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i as u32,
                str_.deref_object(),
                DEFAULT_MODE,
            );
        }
    }
    TaggedObject::from_tagged_impl(
        Factory::new_js_array_with_elements(
            Isolate::factory(isolate),
            DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(elements),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        )
        .deref()
        .base
        .base,
    )
}

pub unsafe fn runtime_string_less_than(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_less_than_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_less_than_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle::<String>::from_handle(args.at::<String>(0));
    let y = DirectHandle::<String>::from_handle(args.at::<String>(1));
    let result = String::compare(isolate, x, y);
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap(isolate), comparison_result_to_bool(Operation::LessThan, result)).base.base,
    )
}

pub unsafe fn runtime_string_less_than_or_equal(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_less_than_or_equal_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_less_than_or_equal_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle::<String>::from_handle(args.at::<String>(0));
    let y = DirectHandle::<String>::from_handle(args.at::<String>(1));
    let result = String::compare(isolate, x, y);
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap(isolate), comparison_result_to_bool(Operation::LessThanOrEqual, result))
            .base
            .base,
    )
}

pub unsafe fn runtime_string_greater_than(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_greater_than_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_greater_than_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle::<String>::from_handle(args.at::<String>(0));
    let y = DirectHandle::<String>::from_handle(args.at::<String>(1));
    let result = String::compare(isolate, x, y);
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap(isolate), comparison_result_to_bool(Operation::GreaterThan, result)).base.base,
    )
}

pub unsafe fn runtime_string_greater_than_or_equal(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_greater_than_or_equal_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_greater_than_or_equal_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle::<String>::from_handle(args.at::<String>(0));
    let y = DirectHandle::<String>::from_handle(args.at::<String>(1));
    let result = String::compare(isolate, x, y);
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap(isolate), comparison_result_to_bool(Operation::GreaterThanOrEqual, result))
            .base
            .base,
    )
}

pub unsafe fn runtime_string_equal(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_equal_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_equal_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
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
    let x = DirectHandle::<String>::with_object(args.at::<String>(0).deref(), isolate);
    let y = DirectHandle::<String>::with_object(args.at::<String>(1).deref(), isolate);
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap(isolate), String::equals_isolate(isolate, x, y)).base.base,
    )
}

pub unsafe fn runtime_string_compare(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_compare_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_compare_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let lhs = DirectHandle::<String>::with_object(
        cast::<TaggedObject, Tagged<String>, String, Object>(args.index(0)),
        isolate,
    );
    let rhs = DirectHandle::<String>::with_object(
        cast::<TaggedObject, Tagged<String>, String, Object>(args.index(1)),
        isolate,
    );
    let result = String::compare(isolate, lhs, rhs);
    TaggedObject::from_tagged_impl(Smi::from_int(result as i32).base)
}

pub unsafe fn runtime_flatten_string(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_flatten_string_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_flatten_string_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let str_ = DirectHandle::<String>::from_handle(args.at::<String>(0));
    TaggedObject::from_tagged_impl(
        String::flatten_isolate_string_direct_handle(isolate, str_, AllocationType::Young).deref().base.base,
    )
}

pub unsafe fn runtime_string_max_length(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_max_length_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_max_length_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    TaggedObject::from_tagged_impl(Smi::from_int(String::MAX_LENGTH as i32).base)
}

pub unsafe fn copy_escaped_raw<Char: Copy>(
    dst: *mut Char,
    src: *const Char,
    src_length: i32,
    indices: *const SmallVector<i32, 2>,
    no_gc: PerThreadAssertScopeEmpty<false>,
) where
    *mut Char: CopyChars<Char> + CopyChars_2,
{
    let replacement_length: usize = 6;
    let mut prev_index: i32 = -1; // Start at -1 to avoid special-casing the first match.
    let mut dst_index: i32 = 0;
    for index in rt::values(<SmallVector<i32, 2>>::begin_const(indices), <SmallVector<i32, 2>>::end_const(indices)) {
        let slice_start = prev_index.wrapping_add(1);
        let slice_end = index;
        if slice_end > slice_start {
            let slice_length = slice_end.wrapping_sub(slice_start);
            <*mut Char as CopyChars<Char>>::copy_chars(
                dst.offset(dst_index as isize),
                src.offset(slice_start as isize),
                slice_length as usize,
            );
            dst_index = dst_index.wrapping_add(slice_length);
        }
        <*mut Char as CopyChars_2>::copy_chars(
            dst.offset(dst_index as isize),
            RUNTIME_STRING_ESCAPE_QUOTES_IMPL_REPLACEMENT.p() as *const i8,
            replacement_length,
        );
        dst_index = dst_index.wrapping_add(replacement_length as i32);
        prev_index = index;
    }
    if prev_index < src_length.wrapping_sub(1) {
        let remaining_length = src_length.wrapping_sub(prev_index).wrapping_sub(1);
        <*mut Char as CopyChars<Char>>::copy_chars(
            dst.offset(dst_index as isize),
            src.offset(prev_index as isize).add(1),
            remaining_length as usize,
        );
    }
}

pub unsafe fn runtime_string_escape_quotes(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_escape_quotes_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_escape_quotes_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut string = DirectHandle::<String>::from_handle(args.at::<String>(0));
    // Equivalent to global replacement `string.replace(/"/g, "&quot")`, but this
    // does not modify any global state (e.g. the regexp match info).

    let string_length = String::length(string.arrow().arrow().arrow()) as i32;
    let quotes = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::lookup_single_character_string_from_code(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        b'"' as u16,
    ));
    string = String::flatten_isolate_string_direct_handle(isolate, string, AllocationType::Young);
    let mut quote_index = String::index_of_string(isolate, string, quotes, 0);
    // No quotes, nothing to do.
    if quote_index == -1 {
        return TaggedObject::from_tagged_impl(string.deref().base.base);
    }
    // Find all quotes.
    rt::object!(SmallVector<i32, 2>, indices = <SmallVector<i32, 2>>::construct_with_init::<{ INLINE_SIZE_2 }>(initializer_list::<i32> { __begin: &[quote_index] as *const [i32; 1] as *const i32, __size: 1 }, rt::zeroed!(allocator<i32>)));
    while quote_index.wrapping_add(1) < string_length {
        quote_index = String::index_of_string(isolate, string, quotes, quote_index.wrapping_add(1) as u32);
        if quote_index == -1 {
            break;
        }
        <SmallVector<i32, 2>>::emplace_back(indices, &raw mut quote_index);
    }
    // original '"'
    let replace_length_factor: usize = 5;
    let result_length = (string_length as usize)
        .wrapping_add(<SmallVector<i32, 2>>::size(indices) as u32 as usize * replace_length_factor)
        as u32;
    let is_one_byte = String::is_one_byte_representation_underneath(string.deref());
    let mut result = DirectHandle::<String>::new();
    if is_one_byte {
        if !FactoryBase::<Factory>::new_raw_one_byte_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            result_length,
            AllocationType::Young,
            AllocationHint::new(),
        )
        .to_direct_handle_2::<String>(&raw mut result)
        {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    } else if !FactoryBase::<Factory>::new_raw_two_byte_string(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        result_length,
        AllocationType::Young,
        AllocationHint::new(),
    )
    .to_direct_handle_2::<String>(&raw mut result)
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    let mut flat_string = rt::room!(FlatContent);
    String::get_flat_content(&raw mut flat_string, string.arrow().arrow().arrow(), &raw const no_gc);
    if is_one_byte {
        let string_vec = FlatContent::to_one_byte_vector(&raw const flat_string);
        let dst = SeqOneByteString::get_chars(
            cast::<DirectHandle<String>, DirectHandle<SeqOneByteString>, SeqOneByteString, String>(result)
                .arrow()
                .arrow()
                .arrow(),
            no_gc,
        );
        copy_escaped_raw::<u8>(dst, string_vec.data(), string_vec.length(), indices, no_gc);
    } else {
        let string_vec = FlatContent::to_uc16_vector(&raw const flat_string);
        let dst = SeqTwoByteString::get_chars(
            cast::<DirectHandle<String>, DirectHandle<SeqTwoByteString>, SeqTwoByteString, String>(result)
                .arrow()
                .arrow()
                .arrow(),
            no_gc,
        );
        copy_escaped_raw::<u16>(dst, string_vec.data(), string_vec.length(), indices, no_gc);
    }
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

pub static RUNTIME_STRING_ESCAPE_QUOTES_IMPL_REPLACEMENT: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"&quot;"));

pub unsafe fn runtime_string_is_well_formed(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_is_well_formed_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_is_well_formed_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let string = DirectHandle::<String>::from_handle(args.at::<String>(0));
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap(isolate), String::is_well_formed_unicode(isolate, string)).base.base,
    )
}

pub unsafe fn runtime_string_to_well_formed(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_to_well_formed_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_to_well_formed_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let source = DirectHandle::<String>::from_handle(args.at::<String>(0));
    if String::is_well_formed_unicode(isolate, source) {
        return TaggedObject::from_tagged_impl(source.deref().base.base);
    }
    // String::is_well_formed_unicode would have returned true above otherwise.
    let length = String::length(source.arrow().arrow().arrow()) as i32;
    let dest = DirectHandle::<SeqTwoByteString>::from_handle(
        FactoryBase::<Factory>::new_raw_two_byte_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length as u32,
            AllocationType::Young,
            AllocationHint::new(),
        )
        .to_handle_checked(),
    );
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    let mut source_contents = rt::room!(FlatContent);
    String::get_flat_content(&raw mut source_contents, source.arrow().arrow().arrow(), &raw const no_gc);
    let source_data = FlatContent::to_uc16_vector(&raw const source_contents).begin();
    let dest_data = SeqTwoByteString::get_chars(dest.arrow().arrow().arrow(), no_gc);
    Utf16::replace_unpaired_surrogates(source_data, dest_data, length as usize);
    TaggedObject::from_tagged_impl(dest.deref().base.base)
}
