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
    pub flags_: i32,
}

impl ScriptOriginOptions {
    #[inline(always)]
    pub unsafe fn new_bool(is_shared_cross_origin: bool, is_opaque: bool, is_wasm: bool, is_module: bool) -> Self {
        Self {
            flags_: if is_shared_cross_origin { Self::kIsSharedCrossOrigin as i32 } else { 0 }
                | if is_wasm { Self::kIsWasm as i32 } else { 0 }
                | if is_opaque { Self::kIsOpaque as i32 } else { 0 }
                | if is_module { Self::kIsModule as i32 } else { 0 },
        }
    }

    #[inline(always)]
    pub unsafe fn new(flags: i32) -> Self {
        Self {
            flags_: flags
                & (Self::kIsSharedCrossOrigin as i32
                    | Self::kIsOpaque as i32
                    | Self::kIsWasm as i32
                    | Self::kIsModule as i32),
        }
    }

    #[inline]
    pub unsafe fn IsSharedCrossOrigin(self) -> bool { (self.flags_ & Self::kIsSharedCrossOrigin as i32) != 0 }

    #[inline]
    pub unsafe fn IsOpaque(self) -> bool { (self.flags_ & Self::kIsOpaque as i32) != 0 }

    #[inline]
    pub unsafe fn IsWasm(self) -> bool { (self.flags_ & Self::kIsWasm as i32) != 0 }

    #[inline]
    pub unsafe fn IsModule(self) -> bool { (self.flags_ & Self::kIsModule as i32) != 0 }

    #[inline]
    pub unsafe fn Flags(self) -> i32 { self.flags_ }
}

pub type ScriptOriginOptions_Enum = u32;
impl ScriptOriginOptions {
    pub const kIsSharedCrossOrigin: ScriptOriginOptions_Enum = 1;
    pub const kIsOpaque: ScriptOriginOptions_Enum = 1 << 1;
    pub const kIsWasm: ScriptOriginOptions_Enum = 1 << 2;
    pub const kIsModule: ScriptOriginOptions_Enum = 1 << 3;
}

/// *
/// The origin, within a file, of a script.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptOrigin {
    pub resource_name_: Local<Value>,
    pub resource_line_offset_: i32,
    pub resource_column_offset_: i32,
    pub options_: ScriptOriginOptions,
    pub script_id_: i32,
    pub source_map_url_: Local<Value>,
    pub host_defined_options_: Local<Data>,
}

impl ScriptOrigin {
    #[inline(always)]
    pub unsafe fn ctor(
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
        (*this).resource_name_ = resource_name;
        (*this).resource_line_offset_ = resource_line_offset;
        (*this).resource_column_offset_ = resource_column_offset;
        (*this).options_ =
            ScriptOriginOptions::new_bool(resource_is_shared_cross_origin, resource_is_opaque, is_wasm, is_module);
        (*this).script_id_ = script_id;
        (*this).source_map_url_ = source_map_url;
        (*this).host_defined_options_ = host_defined_options;
        Self::VerifyHostDefinedOptions(this);
    }

    #[inline(always)]
    pub unsafe fn Options(this: *const Self) -> ScriptOriginOptions { (*this).options_ }
}

/// *
/// An error message.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Message {
    pub _empty: u8,
}

impl Message {
    pub const kNoLineNumberInfo: i32 = 0;

    pub const kNoColumnInfo: i32 = 0;

    pub const kNoScriptIdInfo: i32 = 0;

    pub const kNoWasmFunctionIndexInfo: i32 = -1;
}

impl ScriptOrigin {
    #[inline(always)]
    pub unsafe fn ResourceName(this: *const Self) -> Local<Value> { (*this).resource_name_ }

    #[inline(always)]
    pub unsafe fn GetHostDefinedOptions(this: *const Self) -> Local<Data> { (*this).host_defined_options_ }

    #[inline(always)]
    pub unsafe fn LineOffset(this: *const Self) -> i32 { (*this).resource_line_offset_ }

    #[inline(always)]
    pub unsafe fn ColumnOffset(this: *const Self) -> i32 { (*this).resource_column_offset_ }

    #[inline(always)]
    pub unsafe fn ScriptId(this: *const Self) -> i32 { (*this).script_id_ }

    #[inline(always)]
    pub unsafe fn SourceMapUrl(this: *const Self) -> Local<Value> { (*this).source_map_url_ }
}
