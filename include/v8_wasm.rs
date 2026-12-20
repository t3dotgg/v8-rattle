// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-wasm.h

use crate::include::v8_internal::ManagedTypeId;
use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::lib::memory::{UniquePtrArray_2, default_delete, shared_ptr, unique_ptr};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::utility::exchange;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_js::{WasmModuleCompilationImpl, WasmStreamingImpl};

/// An owned byte buffer with associated size.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwnedBuffer {
    pub buffer: UniquePtrArray_2<[u8; 0], *const u8>,
    pub size: usize,
}

impl OwnedBuffer {
    #[inline]
    pub unsafe fn new() -> Self { Self { buffer: UniquePtrArray_2::<[u8; 0], *const u8>::new(), size: 0 } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniquePtrArray_2::<[u8; 0], *const u8>::destroy(&raw mut (*this).buffer); }

    #[inline]
    pub unsafe fn with_buffer(mut buffer: UniquePtrArray_2<[u8; 0], *const u8>, size: usize) -> Self {
        let _buffer = rt::guard(&raw mut buffer);
        Self { buffer: UniquePtrArray_2::<[u8; 0], *const u8>::new_move(&raw mut buffer), size }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            buffer: UniquePtrArray_2::<[u8; 0], *const u8>::new_move(&raw mut (*other).buffer),
            size: exchange::<usize, i32, i32>(&raw mut (*other).size, 0),
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        if this != other {
            UniquePtrArray_2::<[u8; 0], *const u8>::assign_move(&raw mut (*this).buffer, &raw mut (*other).buffer);
            (*this).size = exchange::<usize, i32, i32>(&raw mut (*other).size, 0);
        }
        this
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).size == 0 }

    #[inline]
    pub unsafe fn as_span(this: *const Self) -> span<u8, *const u8> {
        span::<u8, *const u8>::with_first((*this).buffer.get(), (*this).size)
    }
}

impl rt::Destroy for OwnedBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OwnedBuffer) { OwnedBuffer::destroy(this) }
}

/// Wrapper around a compiled WebAssembly module, which is potentially shared by
/// different WasmModuleObjects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompiledWasmModule {
    pub native_module: shared_ptr<NativeModule>,
    pub source_url: string,
}

impl CompiledWasmModule {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            native_module: <shared_ptr<NativeModule>>::new_copy((*other).native_module),
            source_url: string::new_copy(&raw const (*other).source_url),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).source_url);
        <shared_ptr<NativeModule>>::destroy(&raw mut (*this).native_module);
    }
}

rt::forward!(CompiledWasmModule as NewWithZone<*mut CompiledWasmModule, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(CompiledWasmModule as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl CompiledWasmModule {
    #[inline]
    pub unsafe fn source_url(this: *const Self) -> *const string { &raw const (*this).source_url }
}

impl rt::Destroy for CompiledWasmModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompiledWasmModule) { CompiledWasmModule::destroy(this) }
}

/// An instance of WebAssembly.Memory.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMemoryObject {
    pub _empty: u8,
}

/// An instance of WebAssembly.Module.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleObject {
    pub _empty: u8,
}

/// Options that influence how a Wasm module is compiled. The compile-time
/// import options mirror those accepted by the JS `WebAssembly.Module`
/// constructor (`{ builtins, importedStringConstants }`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleObjectCompileOptions {
    /// Bitwise-or of `Builtins` values to enable as compile-time imports.
    pub builtins: i32,
    /// If non-null, enable imported string constants from the named module
    /// (e.g. "wasm:js/string-constants"). The string must be null-terminated and
    /// remain valid for the duration of the compile call.
    pub imported_string_constants_module: *const i8,
    /// If non-empty, associated with the module's script as its source URL, for
    /// use in stack traces and developer tooling. The string must remain valid
    /// for the duration of the compile call.
    pub source_url: string_view,
}

/// Builtin compile-time imports, mirroring the strings accepted in the
/// `builtins` array of the JS `WebAssembly.Module` constructor options.
/// Combine values with bitwise-or to enable multiple builtins.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileOptionsBuiltins {
    pub _empty: u8,
}

pub type BuiltinsEnum = u32;
impl CompileOptionsBuiltins {
    pub const NONE: BuiltinsEnum = 0;
    /// "js-string"
    pub const JS_STRING: BuiltinsEnum = 1 << 0;
}

/// The V8 interface for WebAssembly streaming compilation. When streaming
/// compilation is initiated, V8 passes a {WasmStreaming} object to the embedder
/// such that the embedder can pass the input bytes for streaming compilation to
/// V8.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreaming {
    pub impl_: unique_ptr<WasmStreamingImpl, default_delete<WasmStreamingImpl>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleCachingInterface {
    pub vptr: *const rt::Table,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleCachingInterfaceVtable {
    pub get_wire_bytes: unsafe fn(*const ModuleCachingInterface) -> span<u8, *const u8>,
    pub set_cached_compiled_module_bytes: unsafe fn(*mut ModuleCachingInterface, span<u8, *const u8>) -> bool,
}

impl WasmStreaming {
    pub const TYPE_ID: ManagedTypeId = ManagedTypeId::WasmStreaming;
}

impl ModuleCachingInterface {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(MODULE_CACHING_INTERFACE_VTABLE) } }
}

#[cfg(not(feature = "libv8.so"))]
pub static MODULE_CACHING_INTERFACE_VTABLE: rt::Const<(rt::VTable<ModuleCachingInterfaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ModuleCachingInterfaceVtable {
            get_wire_bytes: |p0| rt::pure_virtual(),
            set_cached_compiled_module_bytes: |p0, p1| rt::pure_virtual(),
        },
    },));

/// An interface for asynchronous WebAssembly module compilation, to be used e.g.
/// for implementing source phase imports.
/// Note: This interface is experimental and can change or be removed without
/// notice.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleCompilation {
    pub impl_: unique_ptr<WasmModuleCompilationImpl, default_delete<WasmModuleCompilationImpl>>,
}

impl rt::Destroy for WasmModuleCompilation {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmModuleCompilation) { WasmModuleCompilation::destroy(this) }
}

/// The V8 interface for a WebAssembly memory map descriptor. This is an
/// experimental feature that may change and be removed without further
/// communication.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMemoryMapDescriptor {
    pub _empty: u8,
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_wasm.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
