// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-script.h

use crate::include::v8_data::Data;
use crate::include::v8_local_handle::Local;
use crate::include::v8_message::{ScriptOrigin, ScriptOriginOptions};
use crate::include::v8_primitive::String;
use crate::include::v8_value::Value;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::codegen::compiler::{BackgroundDeserializeTask, ScriptStreamingData};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;

/// A container type that holds relevant metadata for module loading.
///
/// This is passed back to the embedder as part of
/// host_import_module_dynamically_callback for module loading.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptOrModule {
    pub _empty: u8,
}

/// A compiled JavaScript script, not yet tied to a Context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnboundScript {
    pub _empty: u8,
}

impl UnboundScript {
    pub const NO_SCRIPT_ID: i32 = 0;
}

/// A compiled JavaScript module, not yet tied to a Context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnboundModuleScript {
    pub _empty: u8,
}

impl UnboundModuleScript {
    pub const NO_SCRIPT_ID: i32 = 0;
}

const _: () = assert!(UnboundModuleScript::NO_SCRIPT_ID == UnboundScript::NO_SCRIPT_ID);

/// A location in JavaScript source.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Location {
    pub line_number: i32,
    pub column_number: i32,
}

impl Location {
    #[inline]
    pub unsafe fn get_line_number(this: *mut Self) -> i32 { (*this).line_number }

    #[inline]
    pub unsafe fn get_column_number(this: *mut Self) -> i32 { (*this).column_number }

    #[inline]
    pub unsafe fn new(line_number: i32, column_number: i32) -> Self { Self { line_number, column_number } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleRequest {
    pub _empty: u8,
}

/// A compiled JavaScript module.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module {
    pub _empty: u8,
}

/// The different states a module can be in.
///
/// This corresponds to the states used in ECMAScript except that "evaluated"
/// is split into Evaluated and Errored, indicating success and failure,
/// respectively.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ModuleStatus {
    Uninstantiated,
    Instantiating,
    Instantiated,
    Evaluating,
    Evaluated,
    Errored,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsCollector {
    pub _empty: u8,
}

/// A compiled JavaScript script, tied to a Context which was active when the
/// script was compiled.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Script {
    pub _empty: u8,
}

impl ScriptType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Classic as i32 || number > Self::Module as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScriptType {
    Classic,
    Module,
}

/// For compiling scripts.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCompiler {
    pub _empty: u8,
}

/// Compilation data that the embedder can cache and pass back to speed up
/// future compilations. The data is produced if the CompilerOptions passed to
/// the compilation functions in ScriptCompiler contains produce_data_to_cache
/// = true. The data to cache can then can be retrieved from
/// UnboundScript.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CachedData {
    /// TODO(marja): Async compilation; add constructors which take a callback
    /// which will be called when V8 no longer needs the data.
    pub data: *const u8,
    pub length: i32,
    pub rejected: bool,
    pub buffer_policy: BufferPolicy,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BufferPolicy {
    BufferNotOwned,
    BufferOwned,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompatibilityCheckResult {
    /// Don't change order/existing values of this enum since it keys into the
    /// `code_cache_reject_reason` histogram. Append-only!
    Success = 0,
    MagicNumberMismatch = 1,
    VersionMismatch = 2,
    SourceMismatch = 3,
    FlagsMismatch = 5,
    ChecksumMismatch = 6,
    InvalidHeader = 7,
    LengthMismatch = 8,
    ReadOnlySnapshotChecksumMismatch = 9,
}

impl CompatibilityCheckResult {
    /// This should always point at the last real enum value.
    pub const LAST: Self = Self::ReadOnlySnapshotChecksumMismatch;
}

impl rt::Destroy for CachedData {
    #[inline(always)]
    unsafe fn destroy(this: *mut CachedData) { CachedData::destroy(this) }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InMemoryCacheResult {
    /// V8 did not attempt to find this script in its in-memory cache.
    NotAttempted,
    /// V8 found a previously compiled copy of this script in its in-memory
    /// cache. Any data generated by a streaming compilation or background
    /// deserialization was abandoned.
    Hit,
    /// V8 didn't have any previously compiled data for this script.
    Miss,
    /// V8 had some previously compiled data for an identical script, but the
    /// data was incomplete.
    Partial,
}

/// Details about what happened during a compilation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationDetails {
    pub in_memory_cache_result: InMemoryCacheResult,
    pub foreground_time_in_microseconds: isize,
    pub background_time_in_microseconds: isize,
}

impl CompilationDetails {
    pub const TIME_NOT_MEASURED: isize = -1;
}

#[cfg(not(feature = "libv8.so"))]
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
    pub compile_hint_callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
    pub compile_hint_callback_data: *mut rt::c_void,
    /// V8 writes this data and never reads it. It exists only to be informative
    /// to the embedder.
    pub compilation_details: CompilationDetails,
}

impl ScriptCompilerSource {
    #[inline(always)]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::destroy_2::<()>(
            &raw mut (*this).consume_cache_task,
        );
        unique_ptr::<CachedData, default_delete<CachedData>>::destroy_2::<()>(&raw mut (*this).cached_data);
    }
}

impl rt::Destroy for ScriptCompilerSource {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScriptCompilerSource) { ScriptCompilerSource::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalSourceStreamBase {
    pub vptr: *const rt::Table,
}

impl ExternalSourceStreamBase {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ExternalSourceStreamBaseVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalSourceStreamBaseVtable {
    pub destroy: unsafe fn(*mut ExternalSourceStreamBase),
    pub delete: unsafe fn(*mut ExternalSourceStreamBase),
}

/// For streaming incomplete script data to V8. The embedder should implement a
/// subclass of this class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalSourceStream {
    pub base: ExternalSourceStreamBase,
}

impl ExternalSourceStream {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ExternalSourceStreamVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ExternalSourceStreamBase::destroy(this as *mut ExternalSourceStreamBase); }

    #[cfg(not(feature = "libv8.so"))]
    /// V8 calls this to request the next chunk of data from the embedder. This
    /// function will be called on a background thread, so it's OK to block and
    /// wait for the data, if the embedder doesn't have data yet. Returns the
    /// length of the data returned. When the data ends, get_more_data should
    /// return 0. Caller takes ownership of the data.
    ///
    /// When streaming UTF-8 data, V8 handles multi-byte characters split between
    /// two data chunks, but doesn't handle multi-byte characters split between
    /// more than two data chunks. The embedder can avoid this problem by always
    /// returning at least 2 bytes of data.
    ///
    /// When streaming UTF-16 data, V8 does not handle characters split between
    /// two data chunks. The embedder has to make sure that chunks have an even
    /// length.
    ///
    /// If the embedder wants to cancel the streaming, they should make the next
    /// get_more_data call return 0. V8 will interpret it as end of data (and most
    /// probably, parsing will fail). The streaming task will return as soon as
    /// V8 has parsed the data it received so far.
    #[inline(always)]
    pub unsafe fn get_more_data(this: *mut Self, src: *mut *const u8) -> usize {
        ((**(this as *const *const ExternalSourceStreamVtable)).get_more_data)(this, src)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalSourceStreamVtable {
    pub destroy: unsafe fn(*mut ExternalSourceStream),
    pub delete: unsafe fn(*mut ExternalSourceStream),
    pub get_more_data: unsafe fn(*mut ExternalSourceStream, *mut *const u8) -> usize,
}

/// For streaming incomplete UTF16-decoded script data to V8 where each chunk
/// can be optionally packed as 1-byte per character if it only contains 1-byte
/// data. The embedder should implement a subclass of this class.
///
/// V8 doesn't take ownership of chunks received through this class, so the
/// embedder is responsible for keeping the data alive until this stream is
/// destroyed, and freeing it afterwards.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlexibleExternalSourceStream {
    pub base: ExternalSourceStreamBase,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChunkEncoding {
    OneByte,
    TwoByte,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlexibleExternalSourceStreamChunk {
    pub data: *const u8,
    pub position: usize,
    pub length_in_characters: usize,
    pub encoding: ChunkEncoding,
}

impl FlexibleExternalSourceStreamChunk {
    #[inline]
    pub unsafe fn new(data: *const u8, position: usize, length_in_characters: usize, encoding: ChunkEncoding) -> Self {
        Self { data, position, length_in_characters, encoding }
    }

    #[inline]
    pub unsafe fn end_position(this: *const Self) -> usize {
        (*this).position.wrapping_add((*this).length_in_characters)
    }
}

impl FlexibleExternalSourceStream {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const FlexibleExternalSourceStreamVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ExternalSourceStreamBase::destroy(this as *mut ExternalSourceStreamBase); }

    #[cfg(not(feature = "libv8.so"))]
    /// Reads the next chunk from the stream. Returns the length of the chunk in
    /// characters.
    /// `src` will point to the data
    /// `encoding` will be set to `OneByte` if the chunk is fully 1-byte and
    /// packed as 1 byte per character, `kTwoByte` otherwise.
    #[inline(always)]
    pub unsafe fn get_next_chunk(this: *mut Self) -> FlexibleExternalSourceStreamChunk {
        ((**(this as *const *const FlexibleExternalSourceStreamVtable)).get_next_chunk)(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlexibleExternalSourceStreamVtable {
    pub destroy: unsafe fn(*mut FlexibleExternalSourceStream),
    pub delete: unsafe fn(*mut FlexibleExternalSourceStream),
    pub get_next_chunk: unsafe fn(*mut FlexibleExternalSourceStream) -> FlexibleExternalSourceStreamChunk,
}

/// Source code which can be streamed into V8 in pieces. It will be parsed
/// while streaming and compiled after parsing has completed. StreamedSource
/// must be kept alive while the streaming task is run (see ScriptStreamingTask
/// below).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamedSource {
    pub impl_: unique_ptr<ScriptStreamingData, default_delete<ScriptStreamingData>>,
    /// V8 writes this data and never reads it. It exists only to be informative
    /// to the embedder.
    pub compilation_details: CompilationDetails,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StreamedSourceEncoding {
    ONE_BYTE,
    TWO_BYTE,
    UTF8,
    WINDOWS_1252,
    FLEXIBLE_UTF16,
}

impl StreamedSource {
    #[inline]
    pub unsafe fn impl_(this: *const Self) -> *mut ScriptStreamingData { (*this).impl_.get() }

    #[inline]
    pub unsafe fn compilation_details(this: *mut Self) -> *mut CompilationDetails {
        &raw mut (*this).compilation_details
    }
}

impl rt::Destroy for StreamedSource {
    #[inline(always)]
    unsafe fn destroy(this: *mut StreamedSource) { StreamedSource::destroy(this) }
}

/// A streaming task which the embedder must run on a background thread to
/// stream scripts into V8. Returned by ScriptCompiler::start_streaming.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptStreamingTask {
    pub data: *mut ScriptStreamingData,
}

impl ScriptStreamingTask {
    #[inline]
    pub unsafe fn new(data: *mut ScriptStreamingData) -> Self { Self { data } }
}

/// A task which the embedder must run on a background thread to
/// consume a V8 code cache. Returned by
/// ScriptCompiler::start_consuming_code_cache.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsumeCodeCacheTask {
    pub impl_: unique_ptr<BackgroundDeserializeTask, default_delete<BackgroundDeserializeTask>>,
}

pub type ScriptCompilerCompileOptions = u32;
impl ScriptCompiler {
    pub const NO_COMPILE_OPTIONS: ScriptCompilerCompileOptions = 0;
    pub const CONSUME_CODE_CACHE: ScriptCompilerCompileOptions = 1 << 0;
    pub const EAGER_COMPILE: ScriptCompilerCompileOptions = 1 << 1;
    pub const PRODUCE_COMPILE_HINTS: ScriptCompilerCompileOptions = 1 << 2;
    pub const CONSUME_COMPILE_HINTS: ScriptCompilerCompileOptions = 1 << 3;
    pub const FOLLOW_COMPILE_HINTS_MAGIC_COMMENT: ScriptCompilerCompileOptions = 1 << 4;
    pub const FOLLOW_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT: ScriptCompilerCompileOptions = 1 << 5;
}

/// The reason for which we are not requesting or providing a code cache.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NoCacheReason {
    NoCacheNoReason = 0,
    NoCacheBecauseCachingDisabled,
    NoCacheBecauseNoResource,
    NoCacheBecauseInlineScript,
    NoCacheBecauseModule,
    NoCacheBecauseStreamingSource,
    NoCacheBecauseInspector,
    NoCacheBecauseScriptTooSmall,
    NoCacheBecauseCacheTooCold,
    NoCacheBecauseV8Extension,
    NoCacheBecauseExtensionModule,
    NoCacheBecausePacScript,
    NoCacheBecauseInDocumentWrite,
    NoCacheBecauseResourceWithNoCacheHandler,
    NoCacheBecauseDeferredProduceCodeCache,
    NoCacheBecauseStaticCodeCache,
    NoCacheBecauseInlineScriptCacheTooCold,
}

impl CompilationDetails {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            in_memory_cache_result: InMemoryCacheResult::NotAttempted,
            foreground_time_in_microseconds: Self::TIME_NOT_MEASURED,
            background_time_in_microseconds: Self::TIME_NOT_MEASURED,
        }
    }
}

impl ExternalSourceStreamBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(EXTERNAL_SOURCE_STREAM_BASE_VTABLE) } }
}

#[cfg(not(feature = "libv8.so"))]
pub static EXTERNAL_SOURCE_STREAM_BASE_VTABLE: rt::Const<(rt::VTable<ExternalSourceStreamBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExternalSourceStreamBaseVtable {
            destroy: ExternalSourceStreamBase::destroy,
            delete: |p0| unsafe {
                ExternalSourceStreamBase::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ExternalSourceStream {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ExternalSourceStreamBase::new() };
        this.base.vptr = rt::table!(EXTERNAL_SOURCE_STREAM_VTABLE);
        this
    }
}

#[cfg(not(feature = "libv8.so"))]
pub static EXTERNAL_SOURCE_STREAM_VTABLE: rt::Const<(rt::VTable<ExternalSourceStreamVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExternalSourceStreamVtable {
            destroy: ExternalSourceStream::destroy,
            delete: |p0| unsafe {
                ExternalSourceStream::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_more_data: |p0, p1| rt::pure_virtual(),
        },
    },));

impl FlexibleExternalSourceStream {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ExternalSourceStreamBase::new() };
        this.base.vptr = rt::table!(FLEXIBLE_EXTERNAL_SOURCE_STREAM_VTABLE);
        this
    }
}

#[cfg(not(feature = "libv8.so"))]
pub static FLEXIBLE_EXTERNAL_SOURCE_STREAM_VTABLE: rt::Const<(rt::VTable<FlexibleExternalSourceStreamVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlexibleExternalSourceStreamVtable {
            destroy: FlexibleExternalSourceStream::destroy,
            delete: |p0| unsafe {
                FlexibleExternalSourceStream::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_next_chunk: |p0| rt::pure_virtual(),
        },
    },));

impl ScriptCompiler {
    #[inline]
    pub unsafe fn compile_options_is_valid(compile_options: ScriptCompilerCompileOptions) -> bool {
        // CONSUME_CODE_CACHE is mutually exclusive with all other flag bits.
        if (compile_options & Self::CONSUME_CODE_CACHE) as i32 != 0 && compile_options != Self::CONSUME_CODE_CACHE {
            return false;
        }
        // EAGER_COMPILE is mutually exclusive with all other flag bits.
        if (compile_options & Self::EAGER_COMPILE) as i32 != 0 && compile_options != Self::EAGER_COMPILE {
            return false;
        }
        // We don't currently support producing and consuming compile hints at the
        // same time.
        let produce_and_consume = Self::PRODUCE_COMPILE_HINTS as i32 | Self::CONSUME_COMPILE_HINTS as i32;
        if (compile_options as i32 & produce_and_consume) == produce_and_consume {
            return false;
        }
        true
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(ExternalSourceStreamBase as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(ExternalSourceStream as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(FlexibleExternalSourceStream as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ScriptCompilerSource {
    /// Source takes ownership of both CachedData and CodeCacheConsumeTask.
    /// The caller *must* ensure that the cached data is from a trusted source.
    #[inline(always)]
    pub unsafe fn with_origin(
        string: Local<String>,
        origin: *const ScriptOrigin,
        data: *mut CachedData,
        consume_cache_task: *mut ConsumeCodeCacheTask,
    ) -> Self {
        Self {
            source_string: string,
            resource_name: ScriptOrigin::resource_name(origin),
            resource_line_offset: ScriptOrigin::line_offset(origin),
            resource_column_offset: ScriptOrigin::column_offset(origin),
            resource_options: ScriptOrigin::options(origin),
            source_map_url: ScriptOrigin::source_map_url(origin),
            host_defined_options: ScriptOrigin::get_host_defined_options(origin),
            cached_data: unique_ptr::<CachedData, default_delete<CachedData>>::with_p(data),
            consume_cache_task: unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::with_p(
                consume_cache_task,
            ),
            compile_hint_callback: None,
            compile_hint_callback_data: std::ptr::null_mut::<rt::c_void>(),
            compilation_details: CompilationDetails::new(),
        }
    }

    /// Source takes ownership of both CachedData and CodeCacheConsumeTask.
    #[inline(always)]
    pub unsafe fn new(
        string: Local<String>,
        data: *mut CachedData,
        consume_cache_task: *mut ConsumeCodeCacheTask,
    ) -> Self {
        Self {
            source_string: string,
            resource_name: Local::<Value>::new(),
            resource_line_offset: -1,
            resource_column_offset: -1,
            resource_options: ScriptOriginOptions::with_is_shared_cross_origin(false, false, false, false),
            source_map_url: Local::<Value>::new(),
            host_defined_options: Local::<Data>::new(),
            cached_data: unique_ptr::<CachedData, default_delete<CachedData>>::with_p(data),
            consume_cache_task: unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::with_p(
                consume_cache_task,
            ),
            compile_hint_callback: None,
            compile_hint_callback_data: std::ptr::null_mut::<rt::c_void>(),
            compilation_details: CompilationDetails::new(),
        }
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn with_origin_and_callback(
        string: Local<String>,
        origin: *const ScriptOrigin,
        callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
        callback_data: *mut rt::c_void,
    ) -> Self {
        Self {
            source_string: string,
            resource_name: ScriptOrigin::resource_name(origin),
            resource_line_offset: ScriptOrigin::line_offset(origin),
            resource_column_offset: ScriptOrigin::column_offset(origin),
            resource_options: ScriptOrigin::options(origin),
            source_map_url: ScriptOrigin::source_map_url(origin),
            host_defined_options: ScriptOrigin::get_host_defined_options(origin),
            cached_data: unique_ptr::<CachedData, default_delete<CachedData>>::new(),
            consume_cache_task: unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::new(),
            compile_hint_callback: callback,
            compile_hint_callback_data: callback_data,
            compilation_details: CompilationDetails::new(),
        }
    }

    /// Ownership of the CachedData or its buffers is *not* transferred to the
    /// caller. The CachedData object is alive as long as the Source object is
    /// alive.
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn get_cached_data(this: *const Self) -> *const CachedData { (*this).cached_data.get() }

    #[inline(always)]
    pub unsafe fn get_resource_options(this: *const Self) -> *const ScriptOriginOptions {
        &raw const (*this).resource_options
    }

    #[inline(always)]
    pub unsafe fn get_compilation_details(this: *const Self) -> *const CompilationDetails {
        &raw const (*this).compilation_details
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_script.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
