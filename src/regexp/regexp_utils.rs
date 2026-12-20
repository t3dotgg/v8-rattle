// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-utils.cc, src/regexp/regexp-utils.h

use crate::include::v8_maybe::{NULL_MAYBE, just_move};
use crate::lib::array::ArrayObjectDirectHandle1;
use crate::src::base::vector::vector_of_array_ref_2;
use crate::src::common::globals::{AllocationType, ShouldThrow, StoreOrigin};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{Isolate, assign_return_on_exception};
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::protectors::Protectors;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::positive_number_to_uint64;
use crate::src::objects::casting::cast;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::heap_object::{HeapObject, is_js_receiver, is_js_regexp_heap_object};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{Object, WriteBarrierMode, is_callable};
use crate::src::objects::oddball_predicates::{is_null_object, is_undefined_object};
use crate::src::objects::property_details::PropertyConstness;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::UnionHeapNumberBigInt;

/// Helper methods for C++ regexp builtins.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utils {
    pub _empty: u8,
}

impl Utils {
    /// Last match info accessors.
    pub unsafe fn generic_capture_getter(
        isolate: *mut Isolate,
        match_info: DirectHandle<RegExpMatchInfo>,
        capture: i32,
        ok: *mut bool,
    ) -> Handle<String> {
        let capture_start_index = RegExpMatchInfo::capture_start_index(capture);
        if capture_start_index >= RegExpMatchInfo::number_of_capture_registers(match_info.arrow().arrow().arrow()) {
            if !ok.is_null() {
                *ok = false;
            }
            return Handle::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase<Factory>));
        }
        let capture_end_index = RegExpMatchInfo::capture_end_index(capture);
        let match_start = RegExpMatchInfo::capture(match_info.arrow().arrow().arrow(), capture_start_index);
        let match_end = RegExpMatchInfo::capture(match_info.arrow().arrow().arrow(), capture_end_index);
        if match_start == -1 || match_end == -1 {
            if !ok.is_null() {
                *ok = false;
            }
            return Handle::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase<Factory>));
        }
        if !ok.is_null() {
            *ok = true;
        }
        let last_subject =
            Handle::<String>::with_object(RegExpMatchInfo::last_subject(match_info.arrow().arrow().arrow()), isolate);
        Factory::new_sub_string_handle(Isolate::factory(isolate), last_subject, match_start as u32, match_end as u32)
    }

    /// Checks if the capture group referred to by index |capture| is part of the
    /// match.
    pub unsafe fn is_matched_capture(match_info: Tagged<RegExpMatchInfo>, capture: i32) -> bool {
        // Sentinel used as failure indicator in other functions.
        if capture == -1 {
            return false;
        }
        let capture_start_index = RegExpMatchInfo::capture_start_index(capture);
        if capture_start_index >= RegExpMatchInfo::number_of_capture_registers(match_info.arrow()) {
            return false;
        }
        let capture_end_index = RegExpMatchInfo::capture_end_index(capture);
        let match_start = RegExpMatchInfo::capture(match_info.arrow(), capture_start_index);
        let match_end = RegExpMatchInfo::capture(match_info.arrow(), capture_end_index);
        match_start != -1 && match_end != -1
    }
}

#[inline(always)]
pub unsafe fn has_initial_regexp_map(isolate: *mut Isolate, recv: Tagged<JSReceiver>) -> bool {
    HeapObject::map(recv.arrow() as *const HeapObject).base.base.eq(JSFunction::initial_map(
        Isolate::regexp_function(isolate).arrow().arrow(),
    )
    .base
    .base)
}

impl Utils {
    /// Last index (RegExp.lastIndex) accessors.
    pub unsafe fn set_last_index(
        isolate: *mut Isolate,
        recv: DirectHandle<JSReceiver>,
        value: usize,
    ) -> MaybeDirectHandle<Object> {
        let value_as_object =
            DirectHandle::<Object>::from_direct_handle_number(FactoryBase::<Factory>::new_number_from_int64::<
                Isolate,
                { AllocationType::Young as u8 },
            >(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                value as isize,
            ));
        if has_initial_regexp_map(isolate, recv.deref()) {
            JSRegExp::set_last_index(
                cast::<Tagged<JSReceiver>, Tagged<JSRegExp>, JSRegExp, JSReceiver>(recv.deref()).arrow(),
                value_as_object.deref_object(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            MaybeDirectHandle::<Object>::from_direct_handle_js_receiver(recv)
        } else {
            MaybeDirectHandle::<Object>::from_maybe_handle(Object::set_property_isolate(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(recv),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::last_index_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )),
                value_as_object,
                StoreOrigin::MaybeKeyed,
                just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
            ))
        }
    }

    pub unsafe fn get_last_index(isolate: *mut Isolate, recv: DirectHandle<JSReceiver>) -> MaybeDirectHandle<Object> {
        if has_initial_regexp_map(isolate, recv.deref()) {
            MaybeDirectHandle::<Object>::from_direct_handle(direct_handle_tagged::<TaggedObject, Object>(
                JSRegExp::last_index(
                    cast::<Tagged<JSReceiver>, Tagged<JSRegExp>, JSRegExp, JSReceiver>(recv.deref()).arrow(),
                ),
                isolate,
            ))
        } else {
            MaybeDirectHandle::<Object>::from_maybe_handle(Object::get_property_isolate(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(recv),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::last_index_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )),
            ))
        }
    }

    /// https://tc39.es/ecma262/#sec-regexpexec
    /// https://tc39.es/ecma262/#sec-regexpexec
    /// Also takes an optional exec method in case our caller has already fetched
    /// exec.
    pub unsafe fn regexp_exec(
        isolate: *mut Isolate,
        regexp: DirectHandle<JSReceiver>,
        string: DirectHandle<String>,
        mut exec_: DirectHandle<Object>,
    ) -> MaybeDirectHandle<UnionHeapNumberBigInt> {
        if is_undefined_object(exec_.deref_object()) {
            if !Object::get_property_isolate(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(regexp),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::exec_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
            )
            .to_direct_handle(&raw mut exec_)
            {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        if is_callable(exec_.deref_object()) {
            let mut args = ArrayObjectDirectHandle1 { __elems: [DirectHandle::<Object>::from_direct_handle(string)] };
            let mut result = DirectHandle::<UnionHeapNumberBigInt>::new();
            if !cast::<MaybeHandle<Object>, MaybeHandle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Object>(
                Execution::call(
                    isolate,
                    exec_,
                    DirectHandle::<Object>::from_direct_handle_js_receiver(regexp),
                    vector_of_array_ref_2::<ArrayObjectDirectHandle1, DirectHandle<Object>>(&raw mut args)
                        .to_object_direct_handle_vector(),
                ),
            )
            .to_direct_handle(&raw mut result)
            {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            if !is_js_receiver(result.deref_3().base) && !is_null_object(result.deref_3().base) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::InvalidRegExpExecResult)
                            .deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return MaybeDirectHandle::from_direct_handle(result);
        }
        if !is_js_regexp_heap_object(regexp.deref().base) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_and_args_string::<DirectHandle<JSReceiver>, JSReceiver>(
                        Isolate::factory(isolate),
                        MessageTemplate::IncompatibleMethodReceiver,
                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"RegExp.prototype.exec".as_ptr(),
                            AllocationType::Young,
                        ),
                        regexp,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let regexp_exec = DirectHandle::<JSFunction>::from_handle(Isolate::regexp_exec_function(isolate));
        let mut args = ArrayObjectDirectHandle1 { __elems: [DirectHandle::<Object>::from_direct_handle(string)] };
        MaybeDirectHandle::from_maybe_handle(cast::<
            MaybeHandle<Object>,
            MaybeHandle<UnionHeapNumberBigInt>,
            UnionHeapNumberBigInt,
            Object,
        >(Execution::call(
            isolate,
            DirectHandle::<Object>::from_direct_handle_js_function(regexp_exec),
            DirectHandle::<Object>::from_direct_handle_js_receiver(regexp),
            vector_of_array_ref_2::<ArrayObjectDirectHandle1, DirectHandle<Object>>(&raw mut args)
                .to_object_direct_handle_vector(),
        )))
    }

    /// Checks whether the given object is an unmodified JSRegExp instance.
    /// Neither the object's map, nor its prototype's map, nor any relevant
    /// method on the prototype may be modified.
    ///
    /// Note: This check is limited may only be used in situations where the only
    /// relevant property is 'exec'.
    pub unsafe fn is_unmodified_regexp(isolate: *mut Isolate, obj: DirectHandle<Object>) -> bool {
        if Isolate::force_slow_path(isolate) {
            return false;
        }
        if !is_js_receiver(obj.deref_object()) {
            return false;
        }
        let recv = cast::<TaggedObject, Tagged<JSReceiver>, JSReceiver, Object>(obj.deref_object());
        if !has_initial_regexp_map(isolate, recv) {
            return false;
        }
        // Check the receiver's prototype's map.
        let proto = TaggedObject::from_tagged_impl(
            Map::prototype(HeapObject::map(recv.arrow() as *const HeapObject).arrow()).base.base,
        );
        if !is_js_receiver(proto) {
            return false;
        }
        let initial_proto_initial_map = DirectHandle::<Map>::from_handle(Isolate::regexp_prototype_map(isolate));
        let proto_map = HeapObject::map(
            cast::<TaggedObject, Tagged<JSReceiver>, JSReceiver, Object>(proto).arrow() as *const HeapObject
        );
        if proto_map.base.base.ne(initial_proto_initial_map.deref().base.base) {
            return false;
        }
        // Check that the "exec" method is unmodified.
        // Check that the index refers to "exec" method (this has to be consistent
        // with the init order in the bootstrapper).
        let exec_index = InternalIndex::new(JSRegExp::EXEC_FUNCTION_DESCRIPTOR_INDEX as usize);
        if !matches!(
            DescriptorArray::get_details(Map::instance_descriptors(proto_map.arrow()).arrow(), exec_index).constness(),
            PropertyConstness::Const
        ) {
            return false;
        }
        // Note: Unlike the more involved check in CSA (see branch_if_fast_regexp), this
        // does not go on to check the actual value of the exec property. This would
        // not be valid since this method is called from places that access the flags
        // property. Similar spots in CSA would use BranchIfFastRegExp_Strict in this
        // case.

        if !Protectors::is_regexp_species_lookup_chain_intact(isolate) {
            return false;
        }
        // The smi check is required to omit to_length(lastIndex) calls with possible
        // user-code execution on the fast path.
        let last_index =
            JSRegExp::last_index(cast::<Tagged<JSReceiver>, Tagged<JSRegExp>, JSRegExp, JSReceiver>(recv).arrow());
        is_smi_object(last_index) && Smi::to_int(last_index) >= 0
    }

    /// https://tc39.es/ecma262/#sec-advancestringindex
    /// advance_string_index ( S, index, unicode )
    pub unsafe fn advance_string_index(string: Tagged<String>, index: usize, unicode: bool) -> usize {
        let string_length = String::length(string.arrow()) as usize;
        if unicode && index < string_length {
            let first = String::get(string.arrow(), index as u32);
            if first >= 0xD800 && first <= 0xDBFF && index + 1 < string_length {
                let second = String::get(string.arrow(), (index + 1) as u32);
                if second >= 0xDC00 && second <= 0xDFFF {
                    return index + 2;
                }
            }
        }
        index.wrapping_add(1)
    }

    pub unsafe fn set_advanced_string_index(
        isolate: *mut Isolate,
        regexp: DirectHandle<JSReceiver>,
        string: DirectHandle<String>,
        unicode: bool,
    ) -> MaybeDirectHandle<Object> {
        let mut last_index_obj = DirectHandle::<Object>::new();
        assign_return_on_exception!(
            &raw mut last_index_obj,
            Object::get_property_isolate(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(regexp),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::last_index_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ))
            )
        );
        assign_return_on_exception!(&raw mut last_index_obj, Object::to_length(isolate, last_index_obj));
        let last_index = positive_number_to_uint64(last_index_obj.deref_object());
        let new_last_index = Self::advance_string_index(string.deref(), last_index, unicode);
        Self::set_last_index(isolate, regexp, new_last_index)
    }
}
