// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/script-details.h

use crate::include::v8_message::ScriptOriginOptions;
use crate::src::common::globals::{REPLMode, repl_mode};
use crate::src::handles::handles::Handle_Object;
use crate::src::handles::maybe_handles::{MaybeHandle_FixedArray, MaybeHandle_Object};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptDetails {
    pub line_offset: i32,
    pub column_offset: i32,
    pub name_obj: MaybeHandle_Object,
    pub source_map_url: MaybeHandle_Object,
    pub host_defined_options: MaybeHandle_Object,
    pub wrapped_arguments: MaybeHandle_FixedArray,
    pub repl_mode: REPLMode,
    pub origin_options: ScriptOriginOptions,
}

impl ScriptDetails {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            line_offset: 0,
            column_offset: 0,
            name_obj: MaybeHandle_Object::new(),
            source_map_url: MaybeHandle_Object::new(),
            host_defined_options: MaybeHandle_Object::new(),
            wrapped_arguments: MaybeHandle_FixedArray::new(),
            repl_mode: repl_mode::kNo,
            origin_options: ScriptOriginOptions::new_bool(false, false, false, false),
        }
    }

    #[inline]
    pub unsafe fn new_Handle_Object(script_name: Handle_Object, origin_options: ScriptOriginOptions) -> Self {
        Self {
            line_offset: 0,
            column_offset: 0,
            name_obj: MaybeHandle_Object::new_Object(script_name),
            source_map_url: MaybeHandle_Object::new(),
            host_defined_options: MaybeHandle_Object::new(),
            wrapped_arguments: MaybeHandle_FixedArray::new(),
            repl_mode: repl_mode::kNo,
            origin_options,
        }
    }
}
