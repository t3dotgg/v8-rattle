// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-raw-json-inl.h, src/objects/js-raw-json.cc, src/objects/js-raw-json.h

use crate::include::v8_maybe::kNullMaybe;
use crate::include::v8_source_location::SourceLocation;
use crate::src::common::globals::{allocation_type, kThrowOnError, new_js_object_type};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, kNullMaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::json::json_parser::JsonParser;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_cef79;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::property_details::FROZEN;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;

impl JSRawJson {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// Returns whether this raw JSON object has the initial layout and the
    /// "rawJSON" property can be directly accessed at sizeof(JSRawJson).
    #[inline]
    pub unsafe fn HasInitialLayout(this: *const Self, isolate: *mut Isolate) -> bool {
        HeapObject::map(&raw const (*this).base.base.base)
            .base
            .base
            .op_eq::<1>(Isolate::js_raw_json_map(isolate).internal_op_deref_const_a21ff().base.base)
    }

    /// https://tc39.es/proposal-json-parse-with-source/#sec-json.rawjson
    pub unsafe fn Create(isolate: *mut Isolate, text: Handle<Object>) -> MaybeDirectHandle<Self> {
        let mut json_string = Handle::<String_>::new();
        if !Object::ToString_Object_Handle(isolate, text).internal_To_T_const_80_722a3(&raw mut json_string) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        let flat = String_::Flatten_String__Handle(isolate, json_string, allocation_type::kYoung);
        if String_::IsOneByteRepresentationUnderneath(flat.internal_op_deref_const_a21ff()) {
            if !JsonParser::<u8>::internal_CheckRawJson_Isolate_ptr_Handle_String__8f84d(isolate, flat) {
                return MaybeDirectHandle::<Self>::new();
            }
        } else if !JsonParser::<u16>::internal_CheckRawJson_Isolate_ptr_Handle_String__236b9(isolate, flat) {
            return MaybeDirectHandle::<Self>::new();
        }
        let result = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectFromMap(
            Isolate::factory(isolate),
            DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::js_raw_json_map(isolate)),
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::InObjectPropertyPutAtOffset(
            result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            size_of::<Self>() as i32,
            Tagged_Object::new_TaggedImpl_1_usize(flat.internal_op_deref_const_a21ff().base.base),
            UPDATE_WRITE_BARRIER,
        );
        JSReceiver::SetIntegrityLevel(
            isolate,
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(result),
            FROZEN,
            kThrowOnError,
        )
        .Check();
        MaybeDirectHandle::<Self>::new_T_259::<Self>(internal_Cast_T_SourceLocation_520_cef79::<JSObject, Self>(
            result,
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRawJson {
    pub base: JSObject,
}
