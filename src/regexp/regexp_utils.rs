// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-utils.cc, src/regexp/regexp-utils.h

use crate::include::v8_maybe::just;
use crate::lib::array::array_1;
use crate::src::base::vector::vector_of_object;
use crate::src::common::globals::{AllocationType, ShouldThrow, StoreOrigin};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{Isolate, assign_return_on_exception_2, throw_new_error};
use crate::src::execution::protectors::Protectors;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::numbers::conversions::positive_number_to_uint64;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{is_js_receiver, is_js_regexp_heap_object};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{Object, WriteBarrierMode, is_callable};
use crate::src::objects::oddball_predicates::{is_null_object, is_undefined_object};
use crate::src::objects::property_details::PropertyConstness;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::JSAny;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::MAX_SAFE_INTEGER};

/// Helper methods for C++ regexp builtins.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utils {
    pub _empty: u8,
}

impl Utils {
    /// Last match info accessors.
    pub unsafe fn generic_capture_getter(
        isolate: Ptr<Isolate>,
        match_info: DirectHandle<RegExpMatchInfo>,
        capture: i32,
        ok: Ptr<bool>,
    ) -> Handle_2<String> {
        let capture_start_index = RegExpMatchInfo::capture_start_index(capture);
        if capture_start_index >= match_info.number_of_capture_registers() {
            if !ok.is_null() {
                *ok.m() = false;
            }
            return Handle_2::from_handle(isolate.factory().empty_string());
        }
        let capture_end_index = RegExpMatchInfo::capture_end_index(capture);
        let match_start = match_info.capture(capture_start_index);
        let match_end = match_info.capture(capture_end_index);
        if match_start == -1 || match_end == -1 {
            if !ok.is_null() {
                *ok.m() = false;
            }
            return Handle_2::from_handle(isolate.factory().empty_string());
        }
        if !ok.is_null() {
            *ok.m() = true;
        }
        let last_subject = Handle_2::with_object(match_info.last_subject(), isolate);
        isolate.factory().new_sub_string_handle(last_subject, match_start as u32, match_end as u32)
    }

    /// Checks if the capture group referred to by index |capture| is part of the
    /// match.
    pub unsafe fn is_matched_capture(match_info: Tagged<RegExpMatchInfo>, capture: i32) -> bool {
        // Sentinel used as failure indicator in other functions.
        if capture == -1 {
            return false;
        }
        let capture_start_index = RegExpMatchInfo::capture_start_index(capture);
        if capture_start_index >= match_info.number_of_capture_registers() {
            return false;
        }
        let capture_end_index = RegExpMatchInfo::capture_end_index(capture);
        let match_start = match_info.capture(capture_start_index);
        let match_end = match_info.capture(capture_end_index);
        match_start != -1 && match_end != -1
    }
}

#[inline(always)]
pub unsafe fn has_initial_regexp_map(isolate: Ptr<Isolate>, recv: Tagged<JSReceiver>) -> bool {
    recv.map().base.base.eq(isolate.regexp_function().initial_map().base.base)
}

impl Utils {
    /// Last index (RegExp.lastIndex) accessors.
    pub unsafe fn set_last_index(
        isolate: Ptr<Isolate>,
        recv: DirectHandle<JSReceiver>,
        value: usize,
    ) -> MaybeDirectHandle<Object> {
        let value_as_object = DirectHandle::<Object, Handle<Object>>::from_direct_handle_number(
            isolate.factory().new_number_from_int64(value as isize),
        );
        if has_initial_regexp_map(isolate, recv.deref()) {
            cast::<JSRegExp, JSReceiver, _, Tagged<JSRegExp>>(recv.deref())
                .set_last_index(value_as_object.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            MaybeDirectHandle::<Object>::from_direct_handle_js_receiver(recv)
        } else {
            MaybeDirectHandle::from_maybe_handle(Object::set_property_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(recv),
                DirectHandle::from_handle_internalized_string(isolate.factory().last_index_string()),
                value_as_object,
                StoreOrigin::MaybeKeyed,
                just(ShouldThrow::ThrowOnError),
            ))
        }
    }

    pub unsafe fn get_last_index(isolate: Ptr<Isolate>, recv: DirectHandle<JSReceiver>) -> MaybeDirectHandle<Object> {
        if has_initial_regexp_map(isolate, recv.deref()) {
            MaybeDirectHandle::from_direct_handle_2(direct_handle_tagged::<Object, _, Handle<Object>>(
                cast::<JSRegExp, JSReceiver, _, Tagged<JSRegExp>>(recv.deref()).last_index(),
                isolate,
            ))
        } else {
            MaybeDirectHandle::from_maybe_handle(Object::get_property_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(recv),
                DirectHandle::from_handle_internalized_string(isolate.factory().last_index_string()),
            ))
        }
    }

    /// https://tc39.es/ecma262/#sec-regexpexec
    /// https://tc39.es/ecma262/#sec-regexpexec
    /// Also takes an optional exec method in case our caller has already fetched
    /// exec.
    pub unsafe fn regexp_exec(
        isolate: Ptr<Isolate>,
        regexp: DirectHandle<JSReceiver>,
        string: DirectHandle<String>,
        mut exec_: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<JSAny> {
        if is_undefined_object(exec_.deref_object()) {
            assign_return_on_exception_2!(
                exec_.p(),
                Object::get_property_isolate(
                    isolate,
                    DirectHandle::from_direct_handle_js_receiver(regexp),
                    DirectHandle::from_handle_internalized_string(isolate.factory().exec_string())
                )
            );
        }
        if is_callable(exec_.deref_object()) {
            let mut args = array_1 { __elems: [DirectHandle::<Object, Handle<Object>>::from_direct_handle(string)] };
            let mut result = DirectHandle::<JSAny, Handle<JSAny>>::new();
            assign_return_on_exception_2!(
                result.p(),
                cast::<JSAny, Object, _, MaybeHandle<JSAny>>(Execution::call(
                    isolate,
                    exec_,
                    DirectHandle::from_direct_handle_js_receiver(regexp),
                    vector_of_object(args.p()).to_vector()
                ))
            );
            if !is_js_receiver(result.deref().base) && !is_null_object(result.deref().base) {
                throw_new_error!(isolate, new_type_error(MessageTemplate::InvalidRegExpExecResult));
            }
            return MaybeDirectHandle::from_direct_handle_2(result);
        }
        if !is_js_regexp_heap_object(regexp.deref().base) {
            throw_new_error!(
                isolate,
                new_type_error_with_2_args_js_receiver_direct_handle(
                    MessageTemplate::IncompatibleMethodReceiver,
                    isolate
                        .factory()
                        .new_string_from_ascii_checked(c"RegExp.prototype.exec".p(), AllocationType::Young),
                    regexp
                )
            );
        }
        let regexp_exec = <DirectHandle<JSFunction>>::from_handle(isolate.regexp_exec_function());
        let mut args = array_1 { __elems: [DirectHandle::<Object, Handle<Object>>::from_direct_handle(string)] };
        MaybeDirectHandle::from_maybe_handle(cast::<JSAny, Object, _, MaybeHandle<JSAny>>(Execution::call(
            isolate,
            DirectHandle::from_direct_handle_js_function(regexp_exec),
            DirectHandle::from_direct_handle_js_receiver(regexp),
            vector_of_object(args.p()).to_vector(),
        )))
    }

    /// Checks whether the given object is an unmodified JSRegExp instance.
    /// Neither the object's map, nor its prototype's map, nor any relevant
    /// method on the prototype may be modified.
    ///
    /// Note: This check is limited may only be used in situations where the only
    /// relevant property is 'exec'.
    pub unsafe fn is_unmodified_regexp(isolate: Ptr<Isolate>, obj: DirectHandle<Object, Handle<Object>>) -> bool {
        if isolate.force_slow_path() {
            return false;
        }
        if !is_js_receiver(obj.deref_object()) {
            return false;
        }
        let recv = cast::<JSReceiver, Object, _, Tagged<JSReceiver>>(obj.deref_object());
        if !has_initial_regexp_map(isolate, recv) {
            return false;
        }
        // Check the receiver's prototype's map.
        let proto = TaggedObject::from_tagged_impl(recv.map().prototype().base.base);
        if !is_js_receiver(proto) {
            return false;
        }
        let initial_proto_initial_map = <DirectHandle<Map>>::from_handle(isolate.regexp_prototype_map());
        let proto_map = cast::<JSReceiver, Object, _, Tagged<JSReceiver>>(proto).map();
        if proto_map.base.base.ne(initial_proto_initial_map.deref().base.base) {
            return false;
        }
        // Check that the "exec" method is unmodified.
        // Check that the index refers to "exec" method (this has to be consistent
        // with the init order in the bootstrapper).
        let exec_index = InternalIndex::new(JSRegExp::EXEC_FUNCTION_DESCRIPTOR_INDEX as usize);
        // DCHECK_EQ(*(isolate->factory()->exec_string()), proto_map->instance_descriptors()->GetKey(kExecIndex));
        if !matches!(proto_map.instance_descriptors().get_details(exec_index).constness(), PropertyConstness::Const) {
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
        let last_index = cast::<JSRegExp, JSReceiver, _, Tagged<JSRegExp>>(recv).last_index();
        is_smi_object(last_index) && Smi::to_int(last_index) >= 0
    }

    /// https://tc39.es/ecma262/#sec-advancestringindex
    /// advance_string_index ( S, index, unicode )
    pub unsafe fn advance_string_index(string: Tagged<String>, index: usize, unicode: bool) -> usize {
        rt::dcheck!(index as f64 <= MAX_SAFE_INTEGER);
        let string_length = string.length() as usize;
        if unicode && index < string_length {
            let first = string.get(index as u32);
            if first >= 0xD800 && first <= 0xDBFF && index + 1 < string_length {
                rt::dcheck!(index < usize::MAX);
                let second = string.get((index + 1) as u32);
                if second >= 0xDC00 && second <= 0xDFFF {
                    return index + 2;
                }
            }
        }
        index.wrapping_add(1)
    }

    pub unsafe fn set_advanced_string_index(
        isolate: Ptr<Isolate>,
        regexp: DirectHandle<JSReceiver>,
        string: DirectHandle<String>,
        unicode: bool,
    ) -> MaybeDirectHandle<Object> {
        let mut last_index_obj = DirectHandle::<Object, Handle<Object>>::new();
        assign_return_on_exception_2!(
            last_index_obj.p(),
            Object::get_property_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(regexp),
                DirectHandle::from_handle_internalized_string(isolate.factory().last_index_string())
            )
        );
        assign_return_on_exception_2!(last_index_obj.p(), Object::to_length(isolate, last_index_obj));
        let last_index = positive_number_to_uint64(last_index_obj.deref_object());
        let new_last_index = Self::advance_string_index(string.deref(), last_index, unicode);
        Self::set_last_index(isolate, regexp, new_last_index)
    }
}
