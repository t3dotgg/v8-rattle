// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-raw-json-inl.h, src/objects/js-raw-json.cc, src/objects/js-raw-json.h

use crate::include::v8_maybe::kNullMaybe;
use crate::include::v8_source_location::SourceLocation;
use crate::src::common::globals::{allocation_type, kThrowOnError, new_js_object_type};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_JSObject, DirectHandle_JSReceiver, DirectHandle_Map, Handle_Object, Handle_String_,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_AllocationSite, MaybeDirectHandle_JSRawJson, kNullMaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::json::json_parser::{JsonParser_u16, JsonParser_u8};
use crate::src::objects::casting::Cast_JSRawJson_JSObject_DirectHandle;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::property_details::FROZEN;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;

impl JSRawJson {
    #[inline]
    pub unsafe fn HasInitialLayout(this: *const Self, isolate: *mut Isolate) -> bool {
        HeapObject::map(&raw const (*this).base.base.base)
            .base
            .base
            .op_eq_1_usize(Isolate::js_raw_json_map(isolate).op_deref().base.base)
    }

    // https://tc39.es/proposal-json-parse-with-source/#sec-json.rawjson
    pub unsafe fn Create(isolate: *mut Isolate, text: Handle_Object) -> MaybeDirectHandle_JSRawJson {
        let mut json_string = Handle_String_::new();
        if !Object::ToString_Object_Handle(isolate, text).To_String_(&raw mut json_string) {
            return MaybeDirectHandle_JSRawJson::new_NullMaybeType(kNullMaybe);
        }
        let flat = String_::Flatten_String__Handle(isolate, json_string, allocation_type::kYoung);
        if String_::IsOneByteRepresentationUnderneath(flat.op_deref()) {
            if !JsonParser_u8::CheckRawJson(isolate, flat) {
                return MaybeDirectHandle_JSRawJson::new();
            }
        } else if !JsonParser_u16::CheckRawJson(isolate, flat) {
            return MaybeDirectHandle_JSRawJson::new();
        }
        let result = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectFromMap(
            Isolate::factory(isolate),
            DirectHandle_Map::new_Map(Isolate::js_raw_json_map(isolate)),
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::InObjectPropertyPutAtOffset(
            result.op_arrow().op_arrow().op_arrow(),
            size_of::<Self>() as i32,
            Tagged_Object::new_TaggedImpl_1_usize(flat.op_deref().base.base),
            UPDATE_WRITE_BARRIER,
        );
        JSReceiver::SetIntegrityLevel(
            isolate,
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(result),
            FROZEN,
            kThrowOnError,
        )
        .Check();
        MaybeDirectHandle_JSRawJson::new_JSRawJson(Cast_JSRawJson_JSObject_DirectHandle(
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
