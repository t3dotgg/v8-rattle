// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-utils.cc, src/regexp/regexp-utils.h

use crate::include::v8_maybe::{Just_ShouldThrow_148, kNullMaybe};
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::vector::VectorOf_array_DirectHandle_Object_1_ref;
use crate::src::common::globals::{allocation_type, kThrowOnError, store_origin};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::array::array_DirectHandle_Object_1;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::protectors::Protectors;
use crate::src::handles::handles::{
    DirectHandle_JSAny, DirectHandle_JSFunction, DirectHandle_JSReceiver, DirectHandle_Map, DirectHandle_Name,
    DirectHandle_Object, DirectHandle_RegExpMatchInfo, DirectHandle_String_, Handle_String_, direct_handle_Object,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_JSAny, MaybeDirectHandle_Object};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::numbers::conversions::PositiveNumberToUint64;
use crate::src::objects::casting::{
    Cast_JSAny_Object_MaybeHandle, Cast_JSReceiver_Object_Tagged, Cast_JSRegExp_JSReceiver_Tagged,
};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::heap_object::{HeapObject, IsJSReceiver, IsJSRegExp_Tagged_HeapObject};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{IsCallable, Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::{IsNull, IsUndefined};
use crate::src::objects::property_details::property_constness;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_JSReceiver, Tagged_Object, Tagged_RegExpMatchInfo, Tagged_String_};

impl Utils {
    // static
    pub unsafe fn GenericCaptureGetter(
        isolate: *mut Isolate,
        match_info: DirectHandle_RegExpMatchInfo,
        capture: i32,
        ok: *mut bool,
    ) -> Handle_String_ {
        let capture_start_index = RegExpMatchInfo::capture_start_index(capture);
        if capture_start_index
            >= RegExpMatchInfo::number_of_capture_registers(match_info.op_arrow().op_arrow().op_arrow())
        {
            if !ok.is_null() {
                *ok = false;
            }
            return Handle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
        }
        let capture_end_index = RegExpMatchInfo::capture_end_index(capture);
        let match_start = RegExpMatchInfo::capture(match_info.op_arrow().op_arrow().op_arrow(), capture_start_index);
        let match_end = RegExpMatchInfo::capture(match_info.op_arrow().op_arrow().op_arrow(), capture_end_index);
        if match_start == -1 || match_end == -1 {
            if !ok.is_null() {
                *ok = false;
            }
            return Handle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
        }
        if !ok.is_null() {
            *ok = true;
        }
        let last_subject = Handle_String_::new_Tagged_String__Isolate_ptr(
            RegExpMatchInfo::last_subject(match_info.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        Factory::NewSubString_String__Handle(
            Isolate::factory(isolate),
            last_subject,
            match_start as u32,
            match_end as u32,
        )
    }

    // static
    pub unsafe fn IsMatchedCapture(match_info: Tagged_RegExpMatchInfo, capture: i32) -> bool {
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
pub unsafe fn HasInitialRegExpMap(isolate: *mut Isolate, recv: Tagged_JSReceiver) -> bool {
    HeapObject::map(recv.op_arrow() as *const HeapObject)
        .base
        .base
        .op_eq_1_usize(JSFunction::initial_map(Isolate::regexp_function(isolate).op_arrow().op_arrow()).base.base)
}

impl Utils {
    pub unsafe fn SetLastIndex(
        isolate: *mut Isolate,
        recv: DirectHandle_JSReceiver,
        value: usize,
    ) -> MaybeDirectHandle_Object {
        let value_as_object =
            DirectHandle_Object::new_Number_DirectHandle_Number(FactoryBase_Factory::NewNumberFromInt64_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                value as isize,
            ));
        if HasInitialRegExpMap(isolate, recv.op_deref()) {
            JSRegExp::set_last_index(
                Cast_JSRegExp_JSReceiver_Tagged(recv.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                value_as_object.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
            MaybeDirectHandle_Object::new_JSReceiver(recv)
        } else {
            MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(Object::SetProperty_Isolate_ptr(
                isolate,
                DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(recv),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::lastIndex_string(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory)),
                value_as_object,
                store_origin::kMaybeKeyed,
                Just_ShouldThrow_148(kThrowOnError),
            ))
        }
    }

    pub unsafe fn GetLastIndex(isolate: *mut Isolate, recv: DirectHandle_JSReceiver) -> MaybeDirectHandle_Object {
        if HasInitialRegExpMap(isolate, recv.op_deref()) {
            MaybeDirectHandle_Object::new_Object_DirectHandle_Object(direct_handle_Object(
                JSRegExp::last_index(
                    Cast_JSRegExp_JSReceiver_Tagged(recv.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                ),
                isolate,
            ))
        } else {
            MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(Object::GetProperty_Isolate_ptr(
                isolate,
                DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(recv),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::lastIndex_string(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory)),
            ))
        }
    }

    // https://tc39.es/ecma262/#sec-regexpexec
    // Also takes an optional exec method in case our caller has already fetched
    // exec.
    pub unsafe fn RegExpExec(
        isolate: *mut Isolate,
        regexp: DirectHandle_JSReceiver,
        string: DirectHandle_String_,
        mut exec_: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSAny {
        if IsUndefined(exec_.op_deref()) {
            if !Object::GetProperty_Isolate_ptr(
                isolate,
                DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(regexp),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::exec_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )),
            )
            .To_Object_DirectHandle_Object_ptr(&raw mut exec_)
            {
                return MaybeDirectHandle_JSAny::new_NullMaybeType(kNullMaybe);
            }
        }
        if IsCallable(exec_.op_deref()) {
            let mut args = array_DirectHandle_Object_1 {
                __elems_: [DirectHandle_Object::new_String__DirectHandle_String_(string)],
            };
            let mut result = DirectHandle_JSAny::new();
            if !Cast_JSAny_Object_MaybeHandle(
                Execution::Call(
                    isolate,
                    exec_,
                    DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(regexp),
                    VectorOf_array_DirectHandle_Object_1_ref(&raw mut args)
                        .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                ),
                SourceLocation::CurrentIfDebug(),
            )
            .To_JSAny_DirectHandle_JSAny_ptr(&raw mut result)
            {
                return MaybeDirectHandle_JSAny::new_NullMaybeType(kNullMaybe);
            }
            if !IsJSReceiver(result.op_deref().base) && !IsNull(result.op_deref().base) {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Isolate::factory(isolate__), message_template::kInvalidRegExpExecResult)
                            .op_deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle_JSAny::new_NullMaybeType(kNullMaybe);
            }
            return MaybeDirectHandle_JSAny::new_JSAny_DirectHandle_JSAny(result);
        }
        if !IsJSRegExp_Tagged_HeapObject(regexp.op_deref().base) {
            let isolate___2 = isolate;
            Isolate::Throw(
                isolate___2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String__21f2(
                        Isolate::factory(isolate___2),
                        message_template::kIncompatibleMethodReceiver,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            c"RegExp.prototype.exec".as_ptr(),
                            allocation_type::kYoung,
                        ),
                        regexp,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_JSAny::new_NullMaybeType(kNullMaybe);
        }
        let regexp_exec = DirectHandle_JSFunction::new_JSFunction(Isolate::regexp_exec_function(isolate));
        let mut args =
            array_DirectHandle_Object_1 { __elems_: [DirectHandle_Object::new_String__DirectHandle_String_(string)] };
        MaybeDirectHandle_JSAny::new_JSAny(Cast_JSAny_Object_MaybeHandle(
            Execution::Call(
                isolate,
                DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(regexp_exec),
                DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(regexp),
                VectorOf_array_DirectHandle_Object_1_ref(&raw mut args)
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
            ),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    pub unsafe fn IsUnmodifiedRegExp(isolate: *mut Isolate, obj: DirectHandle_Object) -> bool {
        if Isolate::force_slow_path(isolate) {
            return false;
        }
        if !IsJSReceiver(obj.op_deref()) {
            return false;
        }
        let recv = Cast_JSReceiver_Object_Tagged(obj.op_deref(), SourceLocation::CurrentIfDebug());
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
        let initial_proto_initial_map = DirectHandle_Map::new_Map(Isolate::regexp_prototype_map(isolate));
        let proto_map = HeapObject::map(
            Cast_JSReceiver_Object_Tagged(proto, SourceLocation::CurrentIfDebug()).op_arrow() as *const HeapObject,
        );
        if proto_map.base.base.op_ne_1_usize(initial_proto_initial_map.op_deref().base.base) {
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
        if !Protectors::IsRegExpSpeciesLookupChainIntact(isolate) {
            return false;
        }
        // The smi check is required to omit ToLength(lastIndex) calls with possible
        // user-code execution on the fast path.
        let last_index =
            JSRegExp::last_index(Cast_JSRegExp_JSReceiver_Tagged(recv, SourceLocation::CurrentIfDebug()).op_arrow());
        IsSmi_Tagged_Object(last_index) && Smi::ToInt(last_index) >= 0
    }

    pub unsafe fn AdvanceStringIndex(string: Tagged_String_, index: usize, unicode: bool) -> usize {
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
        regexp: DirectHandle_JSReceiver,
        string: DirectHandle_String_,
        unicode: bool,
    ) -> MaybeDirectHandle_Object {
        let mut last_index_obj = DirectHandle_Object::new();
        if !Object::GetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(regexp),
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::lastIndex_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
        )
        .To_Object_DirectHandle_Object_ptr(&raw mut last_index_obj)
        {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        if !Object::ToLength(isolate, last_index_obj).To_Object_DirectHandle_Object_ptr(&raw mut last_index_obj) {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        let last_index = PositiveNumberToUint64(last_index_obj.op_deref());
        let new_last_index = Self::AdvanceStringIndex(string.op_deref(), last_index, unicode);
        Self::SetLastIndex(isolate, regexp, new_last_index)
    }
}

// Helper methods for C++ regexp builtins.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utils {
    pub _empty: u8,
}
