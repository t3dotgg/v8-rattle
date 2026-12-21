// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-raw-json-inl.h, src/objects/js-raw-json.cc, src/objects/js-raw-json.h

use crate::src::common::globals::{AllocationType, NewJSObjectType, ShouldThrow};
use crate::src::execution::isolate::{Isolate, assign_return_on_exception};
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::json::json_parser::JsonParser;
use crate::src::objects::casting::cast;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::property_details::FROZEN;
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedObject;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRawJson {
    pub base: JSObject,
}

rt::derives!(JSRawJson, base: JSObject);

impl JSRawJson {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// Returns whether this raw JSON object has the initial layout and the
    /// "rawJSON" property can be directly accessed at sizeof(JSRawJson).
    #[inline]
    pub unsafe fn has_initial_layout(&self, isolate: Ptr<Isolate>) -> bool {
        self.map().base.base.eq(isolate.js_raw_json_map().deref().base.base)
    }

    /// https://tc39.es/proposal-json-parse-with-source/#sec-json.rawjson
    pub unsafe fn create(isolate: Ptr<Isolate>, text: Handle<Object>) -> MaybeDirectHandle<Self> {
        let mut json_string = Handle_2::<String>::new();
        assign_return_on_exception!(json_string.p(), Object::to_string_object_handle(isolate, text));
        let flat = String::flatten_isolate_string_handle(isolate, json_string, AllocationType::Young);
        if String::is_one_byte_representation_underneath(flat.deref()) {
            if !JsonParser::<u8>::check_raw_json(isolate, flat) {
                rt::dcheck!(isolate.has_exception());
                return MaybeDirectHandle::new();
            }
        } else if !JsonParser::<u16>::check_raw_json(isolate, flat) {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::new();
        }
        let result = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object_from_map(
            DirectHandle::from_handle(isolate.js_raw_json_map()),
            AllocationType::Young,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        result.in_object_property_put_at_offset(
            size_of::<Self>() as i32,
            TaggedObject::from_tagged_impl(flat.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        JSReceiver::set_integrity_level(
            isolate,
            DirectHandle::from_direct_handle_js_object(result),
            FROZEN,
            ShouldThrow::ThrowOnError,
        )
        .check();
        MaybeDirectHandle::from_direct_handle(cast::<Self, JSObject, _, DirectHandle<Self>>(result))
    }
}
