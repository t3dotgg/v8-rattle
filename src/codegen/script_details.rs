// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/script-details.h

use crate::include::v8_message::ScriptOriginOptions;
use crate::src::common::globals::REPLMode;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::objects::Object;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptDetails {
    pub line_offset: i32,
    pub column_offset: i32,
    pub name_obj: MaybeHandle<Object>,
    pub source_map_url: MaybeHandle<Object>,
    pub host_defined_options: MaybeHandle<Object>,
    pub wrapped_arguments: MaybeHandle<FixedArray>,
    pub repl_mode: REPLMode,
    pub origin_options: ScriptOriginOptions,
}

impl ScriptDetails {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            line_offset: 0,
            column_offset: 0,
            name_obj: MaybeHandle::<Object>::new(),
            source_map_url: MaybeHandle::<Object>::new(),
            host_defined_options: MaybeHandle::<Object>::new(),
            wrapped_arguments: MaybeHandle::<FixedArray>::new(),
            repl_mode: REPLMode::No,
            origin_options: ScriptOriginOptions::with_is_shared_cross_origin(false, false, false, false),
        }
    }

    #[inline]
    pub unsafe fn with_script_name(script_name: Handle<Object>, origin_options: ScriptOriginOptions) -> Self {
        Self {
            line_offset: 0,
            column_offset: 0,
            name_obj: MaybeHandle::<Object>::from_handle::<Object>(script_name),
            source_map_url: MaybeHandle::<Object>::new(),
            host_defined_options: MaybeHandle::<Object>::new(),
            wrapped_arguments: MaybeHandle::<FixedArray>::new(),
            repl_mode: REPLMode::No,
            origin_options,
        }
    }
}
