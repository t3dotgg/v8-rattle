// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-utils.cc, src/regexp/regexp-utils.h

use crate::include::v8_maybe::{kNullMaybe, v8_Just_T_148_b0ff5};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::array::array_DirectHandle_Object_1;
use crate::src::base::vector::base_VectorOf_T_256_72a91;
use crate::src::common::globals::{ShouldThrow, allocation_type, kThrowOnError, store_origin};
use crate::src::common::message_template::message_template;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::protectors::Protectors;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_Object};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::PositiveNumberToUint64;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_bf315, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, IsJSReceiver, IsJSRegExp_Tagged_HeapObject};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{IsCallable, Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::{IsNull, IsUndefined};
use crate::src::objects::property_details::property_constness;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::union::{JSAny, internal_Union_e13b5};

impl Utils {
    /// Last match info accessors.
    pub unsafe fn GenericCaptureGetter(
        isolate: *mut Isolate,
        match_info: DirectHandle<RegExpMatchInfo>,
        capture: i32,
        ok: *mut bool,
    ) -> Handle<String_> {
        let capture_start_index = RegExpMatchInfo::capture_start_index(capture);
        if capture_start_index
            >= RegExpMatchInfo::number_of_capture_registers(
                match_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )
        {
            if !ok.is_null() {
                *ok = false;
            }
            return Handle::<String_>::new_T_172::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        let capture_end_index = RegExpMatchInfo::capture_end_index(capture);
        let match_start = RegExpMatchInfo::capture(
            match_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            capture_start_index,
        );
        let match_end = RegExpMatchInfo::capture(
            match_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            capture_end_index,
        );
        if match_start == -1 || match_end == -1 {
            if !ok.is_null() {
                *ok = false;
            }
            return Handle::<String_>::new_T_172::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        if !ok.is_null() {
            *ok = true;
        }
        let last_subject = Handle::<String_>::internal_new_T_Isolate_ptr_8d6f3(
            RegExpMatchInfo::last_subject(match_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        Factory::NewSubString_String__Handle(
            Isolate::factory(isolate),
            last_subject,
            match_start as u32,
            match_end as u32,
        )
    }

    /// Checks if the capture group referred to by index |capture| is part of the
    /// match.
    pub unsafe fn IsMatchedCapture(
        match_info: internal_Tagged_c3d49<RegExpMatchInfo, Tagged_HeapObject>,
        capture: i32,
    ) -> bool {
        // Sentinel used as failure indicator in other functions.
        if capture == -1 {
            return false;
        }
        let capture_start_index = RegExpMatchInfo::capture_start_index(capture);
        if capture_start_index >= RegExpMatchInfo::number_of_capture_registers(match_info.op_arrow()) {
            return false;
        }
        let capture_end_index = RegExpMatchInfo::capture_end_index(capture);
        let match_start = RegExpMatchInfo::capture(match_info.op_arrow(), capture_start_index);
        let match_end = RegExpMatchInfo::capture(match_info.op_arrow(), capture_end_index);
        match_start != -1 && match_end != -1
    }
}

#[inline(always)]
pub unsafe fn HasInitialRegExpMap(
    isolate: *mut Isolate,
    recv: internal_Tagged_c3d49<JSReceiver, Tagged_HeapObject>,
) -> bool {
    HeapObject::map(recv.op_arrow() as *const HeapObject).base.base.op_eq::<1>(
        JSFunction::initial_map(Isolate::regexp_function(isolate).internal_op_arrow_const_e867b().op_arrow()).base.base,
    )
}

impl Utils {
    /// Last index (RegExp.lastIndex) accessors.
    pub unsafe fn SetLastIndex(
        isolate: *mut Isolate,
        recv: DirectHandle<JSReceiver>,
        value: usize,
    ) -> MaybeDirectHandle<Object> {
        let value_as_object = DirectHandle::<Object>::new_T_669::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumberFromInt64_0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                value as isize,
            ),
        );
        if HasInitialRegExpMap(isolate, recv.internal_op_deref_const_6bcd5()) {
            JSRegExp::set_last_index(
                internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSRegExp>(
                    recv.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                value_as_object.internal_op_deref_const_1a7e3(),
                UPDATE_WRITE_BARRIER,
            );
            MaybeDirectHandle::<Object>::new_T_259::<JSReceiver>(recv)
        } else {
            MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Object::SetProperty_Isolate_ptr(
                isolate,
                DirectHandle::<JSAny>::new_T_669::<JSReceiver>(recv),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_lastIndex_string_c2485(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                value_as_object,
                store_origin::kMaybeKeyed,
                v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
            ))
        }
    }

    pub unsafe fn GetLastIndex(isolate: *mut Isolate, recv: DirectHandle<JSReceiver>) -> MaybeDirectHandle<Object> {
        if HasInitialRegExpMap(isolate, recv.internal_op_deref_const_6bcd5()) {
            MaybeDirectHandle::<Object>::new_T_259::<Object>(direct_handle_Object(
                JSRegExp::last_index(
                    internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSRegExp>(
                        recv.internal_op_deref_const_6bcd5(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ),
                isolate,
            ))
        } else {
            MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Object::GetProperty_Isolate_ptr(
                isolate,
                DirectHandle::<JSAny>::new_T_669::<JSReceiver>(recv),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_lastIndex_string_c2485(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            ))
        }
    }

    /// https://tc39.es/ecma262/#sec-regexpexec
    /// https://tc39.es/ecma262/#sec-regexpexec
    /// Also takes an optional exec method in case our caller has already fetched
    /// exec.
    pub unsafe fn RegExpExec(
        isolate: *mut Isolate,
        regexp: DirectHandle<JSReceiver>,
        string: DirectHandle<String_>,
        mut exec_: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSAny> {
        if IsUndefined(exec_.internal_op_deref_const_1a7e3()) {
            if !Object::GetProperty_Isolate_ptr(
                isolate,
                DirectHandle::<JSAny>::new_T_669::<JSReceiver>(regexp),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_exec_string_d5d45(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            )
            .internal_To_T_const_85_50569(&raw mut exec_)
            {
                return MaybeDirectHandle::<JSAny>::new_NullMaybeType(kNullMaybe);
            }
        }
        if IsCallable(exec_.internal_op_deref_const_1a7e3()) {
            let mut args =
                array_DirectHandle_Object_1 { __elems_: [DirectHandle::<Object>::new_T_669::<String_>(string)] };
            let mut result = DirectHandle::<JSAny>::new();
            if !internal_Cast_T_SourceLocation_520_bf315::<Object, JSAny>(
                Execution::Call(
                    isolate,
                    exec_,
                    DirectHandle::<Object>::new_T_669::<JSReceiver>(regexp),
                    base_VectorOf_T_256_72a91::<1>(&raw mut args)
                        .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                ),
                SourceLocation::CurrentIfDebug(),
            )
            .internal_To_T_const_85_50569(&raw mut result)
            {
                return MaybeDirectHandle::<JSAny>::new_NullMaybeType(kNullMaybe);
            }
            if !IsJSReceiver(result.internal_op_deref_const_8c205().base)
                && !IsNull(result.internal_op_deref_const_8c205().base)
            {
                let isolate_2 = isolate;
                Isolate::Throw(
                    isolate_2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kInvalidRegExpExecResult)
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<JSAny>::new_NullMaybeType(kNullMaybe);
            }
            return MaybeDirectHandle::<JSAny>::new_T_259::<JSAny>(result);
        }
        if !IsJSRegExp_Tagged_HeapObject(regexp.internal_op_deref_const_6bcd5().base) {
            let isolate_3 = isolate;
            Isolate::Throw(
                isolate_3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_T_1094_12479::<String_, JSReceiver>(
                        Isolate::factory(isolate_3),
                        message_template::kIncompatibleMethodReceiver,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"RegExp.prototype.exec".as_ptr(),
                            allocation_type::kYoung,
                        ),
                        regexp,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<JSAny>::new_NullMaybeType(kNullMaybe);
        }
        let regexp_exec = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::regexp_exec_function(isolate));
        let mut args = array_DirectHandle_Object_1 { __elems_: [DirectHandle::<Object>::new_T_669::<String_>(string)] };
        MaybeDirectHandle::<JSAny>::internal_new_T_271_1b3f5(internal_Cast_T_SourceLocation_520_bf315::<Object, JSAny>(
            Execution::Call(
                isolate,
                DirectHandle::<Object>::new_T_669::<JSFunction>(regexp_exec),
                DirectHandle::<Object>::new_T_669::<JSReceiver>(regexp),
                base_VectorOf_T_256_72a91::<1>(&raw mut args).to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
            ),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    /// Checks whether the given object is an unmodified JSRegExp instance.
    /// Neither the object's map, nor its prototype's map, nor any relevant
    /// method on the prototype may be modified.
    ///
    /// Note: This check is limited may only be used in situations where the only
    /// relevant property is 'exec'.
    pub unsafe fn IsUnmodifiedRegExp(isolate: *mut Isolate, obj: DirectHandle<Object>) -> bool {
        if Isolate::force_slow_path(isolate) {
            return false;
        }
        if !IsJSReceiver(obj.internal_op_deref_const_1a7e3()) {
            return false;
        }
        let recv = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSReceiver>(
            obj.internal_op_deref_const_1a7e3(),
            SourceLocation::CurrentIfDebug(),
        );
        if !HasInitialRegExpMap(isolate, recv) {
            return false;
        }
        // Check the receiver's prototype's map.
        let proto = Tagged_Object::new_TaggedImpl_1_usize(
            Map::prototype(HeapObject::map(recv.op_arrow() as *const HeapObject).op_arrow()).base.base,
        );
        if !IsJSReceiver(proto) {
            return false;
        }
        let initial_proto_initial_map =
            DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::regexp_prototype_map(isolate));
        let proto_map = HeapObject::map(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSReceiver>(proto, SourceLocation::CurrentIfDebug())
                .op_arrow() as *const HeapObject,
        );
        if proto_map.base.base.op_ne::<1>(initial_proto_initial_map.internal_op_deref_const_6bcd5().base.base) {
            return false;
        }
        // Check that the "exec" method is unmodified.
        // Check that the index refers to "exec" method (this has to be consistent
        // with the init order in the bootstrapper).
        let kExecIndex = InternalIndex::new(JSRegExp::kExecFunctionDescriptorIndex as usize);
        if DescriptorArray::GetDetails(Map::instance_descriptors(proto_map.op_arrow()).op_arrow(), kExecIndex)
            .constness()
            != property_constness::kConst
        {
            return false;
        }
        // Note: Unlike the more involved check in CSA (see BranchIfFastRegExp), this
        // does not go on to check the actual value of the exec property. This would
        // not be valid since this method is called from places that access the flags
        // property. Similar spots in CSA would use BranchIfFastRegExp_Strict in this
        // case.

        if !Protectors::IsRegExpSpeciesLookupChainIntact(isolate) {
            return false;
        }
        // The smi check is required to omit ToLength(lastIndex) calls with possible
        // user-code execution on the fast path.
        let last_index = JSRegExp::last_index(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSRegExp>(recv, SourceLocation::CurrentIfDebug())
                .op_arrow(),
        );
        IsSmi_Tagged_Object(last_index) && Smi::ToInt(last_index) >= 0
    }

    /// https://tc39.es/ecma262/#sec-advancestringindex
    /// AdvanceStringIndex ( S, index, unicode )
    pub unsafe fn AdvanceStringIndex(
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        index: usize,
        unicode: bool,
    ) -> usize {
        let string_length = String_::length(string.op_arrow()) as usize;
        if unicode && index < string_length {
            let first = String_::Get(string.op_arrow(), index as u32);
            if first >= 0xD800 && first <= 0xDBFF && index.wrapping_add(1) < string_length {
                let second = String_::Get(string.op_arrow(), index.wrapping_add(1) as u32);
                if second >= 0xDC00 && second <= 0xDFFF {
                    return index.wrapping_add(2);
                }
            }
        }
        index.wrapping_add(1)
    }

    pub unsafe fn SetAdvancedStringIndex(
        isolate: *mut Isolate,
        regexp: DirectHandle<JSReceiver>,
        string: DirectHandle<String_>,
        unicode: bool,
    ) -> MaybeDirectHandle<Object> {
        let mut last_index_obj = DirectHandle::<Object>::new();
        if !Object::GetProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSReceiver>(regexp),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_lastIndex_string_c2485(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
        )
        .internal_To_T_const_85_50569(&raw mut last_index_obj)
        {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        if !Object::ToLength(isolate, last_index_obj).internal_To_T_const_85_50569(&raw mut last_index_obj) {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        let last_index = PositiveNumberToUint64(last_index_obj.internal_op_deref_const_1a7e3());
        let new_last_index = Self::AdvanceStringIndex(string.internal_op_deref_const_6bcd5(), last_index, unicode);
        Self::SetLastIndex(isolate, regexp, new_last_index)
    }
}

/// Helper methods for C++ regexp builtins.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utils {
    pub _empty: u8,
}
