// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-script.h
// What libv8.so has in another form than include/v8_script.rs, or alone.

use super::*;

impl BufferPolicy {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::BufferOwned as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// Source code which can be then compiled to a UnboundScript or Script.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCompilerSource {
    pub source_string: Local<String>,
    /// Origin information
    pub resource_name: Local<Value>,
    pub resource_line_offset: i32,
    pub resource_column_offset: i32,
    pub resource_options: ScriptOriginOptions,
    pub source_map_url: Local<Value>,
    pub host_defined_options: Local<Data>,
    /// Cached data from previous compilation (if a kConsume*Cache flag is
    /// set), or hold newly generated cache data (kProduce*Cache flags) are
    /// set when calling a compile method.
    pub cached_data: unique_ptr<CachedData, default_delete<CachedData>>,
    pub consume_cache_task: unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>,
    /// For requesting compile hints from the embedder.
    pub compile_hint_callback: Option<unsafe extern "C" fn(i32, *mut rt::c_void) -> bool>,
    pub compile_hint_callback_data: *mut rt::c_void,
    /// V8 writes this data and never reads it. It exists only to be informative
    /// to the embedder.
    pub compilation_details: CompilationDetails,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalSourceStreamBaseVtable {
    pub destroy: unsafe extern "C" fn(*mut ExternalSourceStreamBase),
    pub delete: unsafe extern "C" fn(*mut ExternalSourceStreamBase),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalSourceStreamVtable {
    pub destroy: unsafe extern "C" fn(*mut ExternalSourceStream),
    pub delete: unsafe extern "C" fn(*mut ExternalSourceStream),
    pub get_more_data: unsafe extern "C" fn(*mut ExternalSourceStream, *mut *const u8) -> usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlexibleExternalSourceStreamVtable {
    pub destroy: unsafe extern "C" fn(*mut FlexibleExternalSourceStream),
    pub delete: unsafe extern "C" fn(*mut FlexibleExternalSourceStream),
    pub get_next_chunk: unsafe extern "C" fn(*mut FlexibleExternalSourceStream) -> FlexibleExternalSourceStreamChunk,
}

impl StreamedSourceEncoding {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::FLEXIBLE_UTF16 as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

unsafe extern "C" fn external_source_stream_base_vtable_destroy(p0: *mut ExternalSourceStreamBase) {
    ExternalSourceStreamBase::destroy(p0)
}

unsafe extern "C" fn external_source_stream_base_vtable_delete(p0: *mut ExternalSourceStreamBase) {
    ExternalSourceStreamBase::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

pub static EXTERNAL_SOURCE_STREAM_BASE_VTABLE: rt::Const<(rt::VTable<ExternalSourceStreamBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExternalSourceStreamBaseVtable {
            destroy: external_source_stream_base_vtable_destroy,
            delete: external_source_stream_base_vtable_delete,
        },
    },));

unsafe extern "C" fn external_source_stream_vtable_destroy(p0: *mut ExternalSourceStream) {
    ExternalSourceStream::destroy(p0)
}

unsafe extern "C" fn external_source_stream_vtable_delete(p0: *mut ExternalSourceStream) {
    ExternalSourceStream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn external_source_stream_vtable_get_more_data(
    p0: *mut ExternalSourceStream,
    p1: *mut *const u8,
) -> usize {
    rt::pure_virtual()
}

pub static EXTERNAL_SOURCE_STREAM_VTABLE: rt::Const<(rt::VTable<ExternalSourceStreamVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExternalSourceStreamVtable {
            destroy: external_source_stream_vtable_destroy,
            delete: external_source_stream_vtable_delete,
            get_more_data: external_source_stream_vtable_get_more_data,
        },
    },));

unsafe extern "C" fn flexible_external_source_stream_vtable_destroy(p0: *mut FlexibleExternalSourceStream) {
    FlexibleExternalSourceStream::destroy(p0)
}

unsafe extern "C" fn flexible_external_source_stream_vtable_delete(p0: *mut FlexibleExternalSourceStream) {
    FlexibleExternalSourceStream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn flexible_external_source_stream_vtable_get_next_chunk(
    p0: *mut FlexibleExternalSourceStream,
) -> FlexibleExternalSourceStreamChunk {
    rt::pure_virtual()
}

pub static FLEXIBLE_EXTERNAL_SOURCE_STREAM_VTABLE: rt::Const<(rt::VTable<FlexibleExternalSourceStreamVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlexibleExternalSourceStreamVtable {
            destroy: flexible_external_source_stream_vtable_destroy,
            delete: flexible_external_source_stream_vtable_delete,
            get_next_chunk: flexible_external_source_stream_vtable_get_next_chunk,
        },
    },));

impl NoCacheReason {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::NoCacheBecauseInlineScriptCacheTooCold as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}
