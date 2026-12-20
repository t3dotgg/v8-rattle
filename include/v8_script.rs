// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-script.h

use crate::include::v8_data::Data;
use crate::include::v8_local_handle::Local;
use crate::include::v8_message::{ScriptOrigin, ScriptOriginOptions};
use crate::include::v8_primitive::String_;
use crate::include::v8_value::Value;
use crate::lib::__memory::unique_ptr::{
    unique_ptr_BackgroundDeserializeTask, unique_ptr_CachedData, unique_ptr_ConsumeCodeCacheTask,
    unique_ptr_ScriptStreamingData,
};
use crate::src::codegen::compiler::ScriptStreamingData;

/// *
/// A container type that holds relevant metadata for module loading.
///
/// This is passed back to the embedder as part of
/// HostImportModuleDynamicallyCallback for module loading.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptOrModule {
    pub _empty: u8,
}

/// *
/// A compiled JavaScript script, not yet tied to a Context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnboundScript {
    pub _empty: u8,
}

impl UnboundScript {
    pub const kNoScriptId: i32 = 0;
}

/// *
/// A compiled JavaScript module, not yet tied to a Context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnboundModuleScript {
    pub _empty: u8,
}

impl UnboundModuleScript {
    pub const kNoScriptId: i32 = 0;
}

const _: () = assert!(UnboundModuleScript::kNoScriptId == UnboundScript::kNoScriptId);

/// *
/// A location in JavaScript source.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Location {
    pub line_number_: i32,
    pub column_number_: i32,
}

impl Location {
    #[inline]
    pub unsafe fn GetLineNumber(this: *mut Self) -> i32 { (*this).line_number_ }

    #[inline]
    pub unsafe fn GetColumnNumber(this: *mut Self) -> i32 { (*this).column_number_ }

    #[inline]
    pub unsafe fn new(line_number: i32, column_number: i32) -> Self {
        Self { line_number_: line_number, column_number_: column_number }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleRequest {
    pub _empty: u8,
}

/// *
/// A compiled JavaScript module.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module {
    pub _empty: u8,
}

/// *
/// The different states a module can be in.
///
/// This corresponds to the states used in ECMAScript except that "evaluated"
/// is split into kEvaluated and kErrored, indicating success and failure,
/// respectively.
pub type Module_Status = u32;
impl Module {
    pub const kUninstantiated: Module_Status = 0;
    pub const kInstantiating: Module_Status = 1;
    pub const kInstantiated: Module_Status = 2;
    pub const kEvaluating: Module_Status = 3;
    pub const kEvaluated: Module_Status = 4;
    pub const kErrored: Module_Status = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsCollector {
    pub _empty: u8,
}

/// *
/// A compiled JavaScript script, tied to a Context which was active when the
/// script was compiled.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Script {
    pub _empty: u8,
}

pub type ScriptType = i32;
pub mod script_type {
    pub const kClassic: i32 = 0;
    pub const kModule: i32 = 1;
}

/// *
/// For compiling scripts.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCompiler {
    pub _empty: u8,
}

/// *
/// Compilation data that the embedder can cache and pass back to speed up
/// future compilations. The data is produced if the CompilerOptions passed to
/// the compilation functions in ScriptCompiler contains produce_data_to_cache
/// = true. The data to cache can then can be retrieved from
/// UnboundScript.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCompiler_CachedData {
    /// TODO(marja): Async compilation; add constructors which take a callback
    /// which will be called when V8 no longer needs the data.
    pub data: *const u8,
    pub length: i32,
    pub rejected: bool,
    pub buffer_policy: ScriptCompiler_CachedData_BufferPolicy,
}

impl rt::Destroy for ScriptCompiler_CachedData {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScriptCompiler_CachedData) { ScriptCompiler_CachedData::dtor(this) }
}

pub type ScriptCompiler_CachedData_BufferPolicy = u32;
impl ScriptCompiler_CachedData {
    pub const BufferNotOwned: ScriptCompiler_CachedData_BufferPolicy = 0;
    pub const BufferOwned: ScriptCompiler_CachedData_BufferPolicy = 1;
}

pub type ScriptCompiler_CachedData_CompatibilityCheckResult = u32;
impl ScriptCompiler_CachedData {
    /// Don't change order/existing values of this enum since it keys into the
    /// `code_cache_reject_reason` histogram. Append-only!
    pub const kSuccess: ScriptCompiler_CachedData_CompatibilityCheckResult = 0;
    pub const kMagicNumberMismatch: ScriptCompiler_CachedData_CompatibilityCheckResult = 1;
    pub const kVersionMismatch: ScriptCompiler_CachedData_CompatibilityCheckResult = 2;
    pub const kSourceMismatch: ScriptCompiler_CachedData_CompatibilityCheckResult = 3;
    pub const kFlagsMismatch: ScriptCompiler_CachedData_CompatibilityCheckResult = 5;
    pub const kChecksumMismatch: ScriptCompiler_CachedData_CompatibilityCheckResult = 6;
    pub const kInvalidHeader: ScriptCompiler_CachedData_CompatibilityCheckResult = 7;
    pub const kLengthMismatch: ScriptCompiler_CachedData_CompatibilityCheckResult = 8;
    pub const kReadOnlySnapshotChecksumMismatch: ScriptCompiler_CachedData_CompatibilityCheckResult = 9;
    /// This should always point at the last real enum value.
    pub const kLast: ScriptCompiler_CachedData_CompatibilityCheckResult = Self::kReadOnlySnapshotChecksumMismatch;
}

pub type ScriptCompiler_InMemoryCacheResult = i32;
pub mod script_compiler_in_memory_cache_result {
    /// V8 did not attempt to find this script in its in-memory cache.
    pub const kNotAttempted: i32 = 0;
    /// V8 found a previously compiled copy of this script in its in-memory
    /// cache. Any data generated by a streaming compilation or background
    /// deserialization was abandoned.
    pub const kHit: i32 = 1;
    /// V8 didn't have any previously compiled data for this script.
    pub const kMiss: i32 = 2;
    /// V8 had some previously compiled data for an identical script, but the
    /// data was incomplete.
    pub const kPartial: i32 = 3;
}

/// Details about what happened during a compilation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCompiler_CompilationDetails {
    pub in_memory_cache_result: ScriptCompiler_InMemoryCacheResult,
    pub foreground_time_in_microseconds: isize,
    pub background_time_in_microseconds: isize,
}

impl ScriptCompiler_CompilationDetails {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            in_memory_cache_result: script_compiler_in_memory_cache_result::kNotAttempted,
            foreground_time_in_microseconds: Self::kTimeNotMeasured,
            background_time_in_microseconds: Self::kTimeNotMeasured,
        }
    }

    pub const kTimeNotMeasured: isize = -1;
}

/// *
/// Source code which can be then compiled to a UnboundScript or Script.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCompiler_Source {
    pub source_string: Local<String_>,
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
    pub cached_data: unique_ptr_CachedData,
    pub consume_cache_task: unique_ptr_ConsumeCodeCacheTask,
    /// For requesting compile hints from the embedder.
    pub compile_hint_callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
    pub compile_hint_callback_data: *mut rt::c_void,
    /// V8 writes this data and never reads it. It exists only to be informative
    /// to the embedder.
    pub compilation_details: ScriptCompiler_CompilationDetails,
}

impl rt::Destroy for ScriptCompiler_Source {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScriptCompiler_Source) { ScriptCompiler_Source::dtor(this) }
}

impl ScriptCompiler_Source {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_ConsumeCodeCacheTask::__Cr_dtor_768c3(&raw mut (*this).consume_cache_task);
        unique_ptr_CachedData::__Cr_dtor_32ff3(&raw mut (*this).cached_data);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCompiler_ExternalSourceStreamBase_vtable {
    pub destroy: unsafe fn(*mut ScriptCompiler_ExternalSourceStreamBase),
    pub delete: unsafe fn(*mut ScriptCompiler_ExternalSourceStreamBase),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCompiler_ExternalSourceStreamBase {
    pub vptr: *const rt::Table,
}

pub static ScriptCompiler_ExternalSourceStreamBase_VTABLE: rt::Const<(
    rt::VTable<ScriptCompiler_ExternalSourceStreamBase_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScriptCompiler_ExternalSourceStreamBase_vtable {
        destroy: ScriptCompiler_ExternalSourceStreamBase::dtor,
        delete: |p0| unsafe {
            ScriptCompiler_ExternalSourceStreamBase::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ScriptCompiler_ExternalSourceStreamBase {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const ScriptCompiler_ExternalSourceStreamBase_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// *
/// For streaming incomplete script data to V8. The embedder should implement a
/// subclass of this class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCompiler_ExternalSourceStream {
    pub base: ScriptCompiler_ExternalSourceStreamBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCompiler_ExternalSourceStream_vtable {
    pub destroy: unsafe fn(*mut ScriptCompiler_ExternalSourceStream),
    pub delete: unsafe fn(*mut ScriptCompiler_ExternalSourceStream),
    pub GetMoreData: unsafe fn(*mut ScriptCompiler_ExternalSourceStream, *mut *const u8) -> usize,
}

pub static ScriptCompiler_ExternalSourceStream_VTABLE: rt::Const<(
    rt::VTable<ScriptCompiler_ExternalSourceStream_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScriptCompiler_ExternalSourceStream_vtable {
        destroy: ScriptCompiler_ExternalSourceStream::dtor,
        delete: |p0| unsafe {
            ScriptCompiler_ExternalSourceStream::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetMoreData: |p0, p1| rt::pure_virtual(),
    },
},));

impl ScriptCompiler_ExternalSourceStream {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ScriptCompiler_ExternalSourceStreamBase::new() };
        this.base.vptr = &raw const ScriptCompiler_ExternalSourceStream_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ScriptCompiler_ExternalSourceStreamBase::dtor(this as *mut ScriptCompiler_ExternalSourceStreamBase);
    }
}

/// *
/// For streaming incomplete UTF16-decoded script data to V8 where each chunk
/// can be optionally packed as 1-byte per character if it only contains 1-byte
/// data. The embedder should implement a subclass of this class.
///
/// V8 doesn't take ownership of chunks received through this class, so the
/// embedder is responsible for keeping the data alive until this stream is
/// destroyed, and freeing it afterwards.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCompiler_FlexibleExternalSourceStream {
    pub base: ScriptCompiler_ExternalSourceStreamBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCompiler_FlexibleExternalSourceStream_vtable {
    pub destroy: unsafe fn(*mut ScriptCompiler_FlexibleExternalSourceStream),
    pub delete: unsafe fn(*mut ScriptCompiler_FlexibleExternalSourceStream),
    pub GetNextChunk: unsafe fn(
        *mut ScriptCompiler_FlexibleExternalSourceStream,
    ) -> ScriptCompiler_FlexibleExternalSourceStream_Chunk,
}

pub static ScriptCompiler_FlexibleExternalSourceStream_VTABLE: rt::Const<(
    rt::VTable<ScriptCompiler_FlexibleExternalSourceStream_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScriptCompiler_FlexibleExternalSourceStream_vtable {
        destroy: ScriptCompiler_FlexibleExternalSourceStream::dtor,
        delete: |p0| unsafe {
            ScriptCompiler_FlexibleExternalSourceStream::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetNextChunk: |p0| rt::pure_virtual(),
    },
},));

impl ScriptCompiler_FlexibleExternalSourceStream {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ScriptCompiler_ExternalSourceStreamBase::new() };
        this.base.vptr = &raw const ScriptCompiler_FlexibleExternalSourceStream_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub type ScriptCompiler_FlexibleExternalSourceStream_ChunkEncoding = i32;
pub mod script_compiler_flexible_external_source_stream_chunk_encoding {
    pub const kOneByte: i32 = 0;
    pub const kTwoByte: i32 = 1;
}

impl ScriptCompiler_FlexibleExternalSourceStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ScriptCompiler_ExternalSourceStreamBase::dtor(this as *mut ScriptCompiler_ExternalSourceStreamBase);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCompiler_FlexibleExternalSourceStream_Chunk {
    pub data: *const u8,
    pub position: usize,
    pub length_in_characters: usize,
    pub encoding: ScriptCompiler_FlexibleExternalSourceStream_ChunkEncoding,
}

impl ScriptCompiler_FlexibleExternalSourceStream_Chunk {
    #[inline]
    pub unsafe fn new(
        data: *const u8,
        position: usize,
        length_in_characters: usize,
        encoding: ScriptCompiler_FlexibleExternalSourceStream_ChunkEncoding,
    ) -> Self {
        Self { data, position, length_in_characters, encoding }
    }

    #[inline]
    pub unsafe fn end_position(this: *const Self) -> usize {
        (*this).position.wrapping_add((*this).length_in_characters)
    }
}

/// *
/// Source code which can be streamed into V8 in pieces. It will be parsed
/// while streaming and compiled after parsing has completed. StreamedSource
/// must be kept alive while the streaming task is run (see ScriptStreamingTask
/// below).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCompiler_StreamedSource {
    pub impl_: unique_ptr_ScriptStreamingData,
    /// V8 writes this data and never reads it. It exists only to be informative
    /// to the embedder.
    pub compilation_details_: ScriptCompiler_CompilationDetails,
}

impl rt::Destroy for ScriptCompiler_StreamedSource {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScriptCompiler_StreamedSource) { ScriptCompiler_StreamedSource::dtor(this) }
}

pub type ScriptCompiler_StreamedSource_Encoding = u32;
impl ScriptCompiler_StreamedSource {
    pub const ONE_BYTE: ScriptCompiler_StreamedSource_Encoding = 0;
    pub const TWO_BYTE: ScriptCompiler_StreamedSource_Encoding = 1;
    pub const UTF8: ScriptCompiler_StreamedSource_Encoding = 2;
    pub const WINDOWS_1252: ScriptCompiler_StreamedSource_Encoding = 3;
    pub const FLEXIBLE_UTF16: ScriptCompiler_StreamedSource_Encoding = 4;

    #[inline]
    pub unsafe fn impl_(this: *const Self) -> *mut ScriptStreamingData { (*this).impl_.get() }

    #[inline]
    pub unsafe fn compilation_details(this: *mut Self) -> *mut ScriptCompiler_CompilationDetails {
        &raw mut (*this).compilation_details_
    }
}

/// *
/// A streaming task which the embedder must run on a background thread to
/// stream scripts into V8. Returned by ScriptCompiler::StartStreaming.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCompiler_ScriptStreamingTask {
    pub data_: *mut ScriptStreamingData,
}

impl ScriptCompiler_ScriptStreamingTask {
    #[inline]
    pub unsafe fn new(data: *mut ScriptStreamingData) -> Self { Self { data_: data } }
}

/// *
/// A task which the embedder must run on a background thread to
/// consume a V8 code cache. Returned by
/// ScriptCompiler::StartConsumingCodeCache.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCompiler_ConsumeCodeCacheTask {
    pub impl_: unique_ptr_BackgroundDeserializeTask,
}

pub type ScriptCompiler_CompileOptions = u32;
impl ScriptCompiler {
    pub const kNoCompileOptions: ScriptCompiler_CompileOptions = 0;
    pub const kConsumeCodeCache: ScriptCompiler_CompileOptions = 1 << 0;
    pub const kEagerCompile: ScriptCompiler_CompileOptions = 1 << 1;
    pub const kProduceCompileHints: ScriptCompiler_CompileOptions = 1 << 2;
    pub const kConsumeCompileHints: ScriptCompiler_CompileOptions = 1 << 3;
    pub const kFollowCompileHintsMagicComment: ScriptCompiler_CompileOptions = 1 << 4;
    pub const kFollowCompileHintsPerFunctionMagicComment: ScriptCompiler_CompileOptions = 1 << 5;

    #[inline]
    pub unsafe fn CompileOptionsIsValid(compile_options: ScriptCompiler_CompileOptions) -> bool {
        // kConsumeCodeCache is mutually exclusive with all other flag bits.
        if (compile_options & Self::kConsumeCodeCache) as i32 != 0 && compile_options != Self::kConsumeCodeCache {
            return false;
        }
        // kEagerCompile is mutually exclusive with all other flag bits.
        if (compile_options & Self::kEagerCompile) as i32 != 0 && compile_options != Self::kEagerCompile {
            return false;
        }
        // We don't currently support producing and consuming compile hints at the
        // same time.
        let produce_and_consume = Self::kProduceCompileHints as i32 | Self::kConsumeCompileHints as i32;
        if (compile_options as i32 & produce_and_consume) == produce_and_consume {
            return false;
        }
        true
    }
}

/// *
/// The reason for which we are not requesting or providing a code cache.
pub type ScriptCompiler_NoCacheReason = u32;
impl ScriptCompiler {
    pub const kNoCacheNoReason: ScriptCompiler_NoCacheReason = 0;
    pub const kNoCacheBecauseCachingDisabled: ScriptCompiler_NoCacheReason = 1;
    pub const kNoCacheBecauseNoResource: ScriptCompiler_NoCacheReason = 2;
    pub const kNoCacheBecauseInlineScript: ScriptCompiler_NoCacheReason = 3;
    pub const kNoCacheBecauseModule: ScriptCompiler_NoCacheReason = 4;
    pub const kNoCacheBecauseStreamingSource: ScriptCompiler_NoCacheReason = 5;
    pub const kNoCacheBecauseInspector: ScriptCompiler_NoCacheReason = 6;
    pub const kNoCacheBecauseScriptTooSmall: ScriptCompiler_NoCacheReason = 7;
    pub const kNoCacheBecauseCacheTooCold: ScriptCompiler_NoCacheReason = 8;
    pub const kNoCacheBecauseV8Extension: ScriptCompiler_NoCacheReason = 9;
    pub const kNoCacheBecauseExtensionModule: ScriptCompiler_NoCacheReason = 10;
    pub const kNoCacheBecausePacScript: ScriptCompiler_NoCacheReason = 11;
    pub const kNoCacheBecauseInDocumentWrite: ScriptCompiler_NoCacheReason = 12;
    pub const kNoCacheBecauseResourceWithNoCacheHandler: ScriptCompiler_NoCacheReason = 13;
    pub const kNoCacheBecauseDeferredProduceCodeCache: ScriptCompiler_NoCacheReason = 14;
    pub const kNoCacheBecauseStaticCodeCache: ScriptCompiler_NoCacheReason = 15;
    pub const kNoCacheBecauseInlineScriptCacheTooCold: ScriptCompiler_NoCacheReason = 16;
}

impl ScriptCompiler_Source {
    /// Source takes ownership of both CachedData and CodeCacheConsumeTask.
    /// The caller *must* ensure that the cached data is from a trusted source.
    #[inline(always)]
    pub unsafe fn new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
        string: Local<String_>,
        origin: *const ScriptOrigin,
        data: *mut ScriptCompiler_CachedData,
        consume_cache_task: *mut ScriptCompiler_ConsumeCodeCacheTask,
    ) -> Self {
        Self {
            source_string: string,
            resource_name: ScriptOrigin::ResourceName(origin),
            resource_line_offset: ScriptOrigin::LineOffset(origin),
            resource_column_offset: ScriptOrigin::ColumnOffset(origin),
            resource_options: ScriptOrigin::Options(origin),
            source_map_url: ScriptOrigin::SourceMapUrl(origin),
            host_defined_options: ScriptOrigin::GetHostDefinedOptions(origin),
            cached_data: unique_ptr_CachedData::new_165(data),
            consume_cache_task: unique_ptr_ConsumeCodeCacheTask::new_165(consume_cache_task),
            compile_hint_callback: None,
            compile_hint_callback_data: std::ptr::null_mut::<rt::c_void>(),
            compilation_details: ScriptCompiler_CompilationDetails::new(),
        }
    }

    /// Source takes ownership of both CachedData and CodeCacheConsumeTask.
    #[inline(always)]
    pub unsafe fn new(
        string: Local<String_>,
        data: *mut ScriptCompiler_CachedData,
        consume_cache_task: *mut ScriptCompiler_ConsumeCodeCacheTask,
    ) -> Self {
        Self {
            source_string: string,
            resource_name: Local::<Value>::new(),
            resource_line_offset: -1,
            resource_column_offset: -1,
            resource_options: ScriptOriginOptions::new_bool(false, false, false, false),
            source_map_url: Local::<Value>::new(),
            host_defined_options: Local::<Data>::new(),
            cached_data: unique_ptr_CachedData::new_165(data),
            consume_cache_task: unique_ptr_ConsumeCodeCacheTask::new_165(consume_cache_task),
            compile_hint_callback: None,
            compile_hint_callback_data: std::ptr::null_mut::<rt::c_void>(),
            compilation_details: ScriptCompiler_CompilationDetails::new(),
        }
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn new_Local_String__ScriptOrigin_ref_fn_void_ptr(
        string: Local<String_>,
        origin: *const ScriptOrigin,
        callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
        callback_data: *mut rt::c_void,
    ) -> Self {
        Self {
            source_string: string,
            resource_name: ScriptOrigin::ResourceName(origin),
            resource_line_offset: ScriptOrigin::LineOffset(origin),
            resource_column_offset: ScriptOrigin::ColumnOffset(origin),
            resource_options: ScriptOrigin::Options(origin),
            source_map_url: ScriptOrigin::SourceMapUrl(origin),
            host_defined_options: ScriptOrigin::GetHostDefinedOptions(origin),
            cached_data: unique_ptr_CachedData::new_157(),
            consume_cache_task: unique_ptr_ConsumeCodeCacheTask::new_157(),
            compile_hint_callback: callback,
            compile_hint_callback_data: callback_data,
            compilation_details: ScriptCompiler_CompilationDetails::new(),
        }
    }

    /// Ownership of the CachedData or its buffers is *not* transferred to the
    /// caller. The CachedData object is alive as long as the Source object is
    /// alive.
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn GetCachedData(this: *const Self) -> *const ScriptCompiler_CachedData { (*this).cached_data.get() }

    #[inline(always)]
    pub unsafe fn GetResourceOptions(this: *const Self) -> *const ScriptOriginOptions {
        &raw const (*this).resource_options
    }

    #[inline(always)]
    pub unsafe fn GetCompilationDetails(this: *const Self) -> *const ScriptCompiler_CompilationDetails {
        &raw const (*this).compilation_details
    }
}
