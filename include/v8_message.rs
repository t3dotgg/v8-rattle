// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-message.h

use crate::include::v8_data::Data;
use crate::include::v8_local_handle::Local;
use crate::include::v8_value::Value;

/// *
/// The optional attributes of ScriptOrigin.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptOriginOptions {
    pub flags: i32,
}

pub type ScriptOriginOptionsEnum = u32;
impl ScriptOriginOptions {
    pub const IS_SHARED_CROSS_ORIGIN: ScriptOriginOptionsEnum = 1;
    pub const IS_OPAQUE: ScriptOriginOptionsEnum = 1 << 1;
    pub const IS_WASM: ScriptOriginOptionsEnum = 1 << 2;
    pub const IS_MODULE: ScriptOriginOptionsEnum = 1 << 3;

    #[inline(always)]
    pub unsafe fn with_is_shared_cross_origin(
        is_shared_cross_origin: bool,
        is_opaque: bool,
        is_wasm: bool,
        is_module: bool,
    ) -> Self {
        Self {
            flags: if is_shared_cross_origin { Self::IS_SHARED_CROSS_ORIGIN as i32 } else { 0 }
                | if is_wasm { Self::IS_WASM as i32 } else { 0 }
                | if is_opaque { Self::IS_OPAQUE as i32 } else { 0 }
                | if is_module { Self::IS_MODULE as i32 } else { 0 },
        }
    }

    #[inline(always)]
    pub unsafe fn new(flags: i32) -> Self {
        Self {
            flags: flags
                & (Self::IS_SHARED_CROSS_ORIGIN as i32
                    | Self::IS_OPAQUE as i32
                    | Self::IS_WASM as i32
                    | Self::IS_MODULE as i32),
        }
    }

    #[inline]
    pub unsafe fn is_shared_cross_origin(self) -> bool { (self.flags & Self::IS_SHARED_CROSS_ORIGIN as i32) != 0 }

    #[inline]
    pub unsafe fn is_opaque(self) -> bool { (self.flags & Self::IS_OPAQUE as i32) != 0 }

    #[inline]
    pub unsafe fn is_wasm(self) -> bool { (self.flags & Self::IS_WASM as i32) != 0 }

    #[inline]
    pub unsafe fn is_module(self) -> bool { (self.flags & Self::IS_MODULE as i32) != 0 }

    #[inline]
    pub unsafe fn flags(self) -> i32 { self.flags }
}

/// *
/// The origin, within a file, of a script.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptOrigin {
    pub resource_name: Local<Value>,
    pub resource_line_offset: i32,
    pub resource_column_offset: i32,
    pub options: ScriptOriginOptions,
    pub script_id: i32,
    pub source_map_url: Local<Value>,
    pub host_defined_options: Local<Data>,
}

impl ScriptOrigin {
    #[inline(always)]
    pub unsafe fn construct(
        this: *mut Self,
        resource_name: Local<Value>,
        resource_line_offset: i32,
        resource_column_offset: i32,
        resource_is_shared_cross_origin: bool,
        script_id: i32,
        source_map_url: Local<Value>,
        resource_is_opaque: bool,
        is_wasm: bool,
        is_module: bool,
        host_defined_options: Local<Data>,
    ) {
        (*this).resource_name = resource_name;
        (*this).resource_line_offset = resource_line_offset;
        (*this).resource_column_offset = resource_column_offset;
        (*this).options = ScriptOriginOptions::with_is_shared_cross_origin(
            resource_is_shared_cross_origin,
            resource_is_opaque,
            is_wasm,
            is_module,
        );
        (*this).script_id = script_id;
        (*this).source_map_url = source_map_url;
        (*this).host_defined_options = host_defined_options;
        Self::verify_host_defined_options(this);
    }

    #[inline(always)]
    pub unsafe fn options(this: *const Self) -> ScriptOriginOptions { (*this).options }
}

/// *
/// An error message.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Message {
    pub _empty: u8,
}

impl Message {
    pub const NO_LINE_NUMBER_INFO: i32 = 0;

    pub const NO_COLUMN_INFO: i32 = 0;

    pub const NO_SCRIPT_ID_INFO: i32 = 0;

    pub const NO_WASM_FUNCTION_INDEX_INFO: i32 = -1;
}

impl ScriptOrigin {
    #[inline(always)]
    pub unsafe fn resource_name(this: *const Self) -> Local<Value> { (*this).resource_name }

    #[inline(always)]
    pub unsafe fn get_host_defined_options(this: *const Self) -> Local<Data> { (*this).host_defined_options }

    #[inline(always)]
    pub unsafe fn line_offset(this: *const Self) -> i32 { (*this).resource_line_offset }

    #[inline(always)]
    pub unsafe fn column_offset(this: *const Self) -> i32 { (*this).resource_column_offset }

    #[inline(always)]
    pub unsafe fn script_id(this: *const Self) -> i32 { (*this).script_id }

    #[inline(always)]
    pub unsafe fn source_map_url(this: *const Self) -> Local<Value> { (*this).source_map_url }
}
