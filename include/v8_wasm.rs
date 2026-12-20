// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-wasm.h

use crate::include::v8_internal::{ManagedTypeId, managed_type_id};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Impl_92705, unique_ptr_WasmStreamingImpl, unique_ptr_const_u8_array,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::copies::lib::__utility::exchange::exchange_usize_i32;
use crate::src::wasm::wasm_code_manager::NativeModule;

/// *
/// An owned byte buffer with associated size.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwnedBuffer {
    pub buffer: unique_ptr_const_u8_array,
    pub size: usize,
}

impl rt::Destroy for OwnedBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OwnedBuffer) { OwnedBuffer::dtor(this) }
}

impl OwnedBuffer {
    #[inline]
    pub unsafe fn new() -> Self { Self { buffer: unique_ptr_const_u8_array::__Cr_new_435_25e41(), size: 0 } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_const_u8_array::__Cr_dtor_a338f(&raw mut (*this).buffer); }

    #[inline]
    pub unsafe fn new_unique_ptr_const_u8_array(mut buffer: unique_ptr_const_u8_array, size: usize) -> Self {
        let _buffer = rt::guard(&raw mut buffer);
        Self { buffer: unique_ptr_const_u8_array::__Cr_new_T_288ed(&raw mut buffer), size }
    }

    #[inline]
    pub unsafe fn new_OwnedBuffer_ref(other: *mut Self) -> Self {
        Self {
            buffer: unique_ptr_const_u8_array::__Cr_new_T_288ed(&raw mut (*other).buffer),
            size: exchange_usize_i32(&raw mut (*other).size, 0),
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this != other {
            unique_ptr_const_u8_array::__Cr_op_assign_T_9af7d(&raw mut (*this).buffer, &raw mut (*other).buffer);
            (*this).size = exchange_usize_i32(&raw mut (*other).size, 0);
        }
        this
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).size == 0 }

    #[inline]
    pub unsafe fn as_span(this: *const Self) -> __Cr_span_af3c9<u8, *const u8> {
        __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865((*this).buffer.get(), (*this).size)
    }
}

/// *
/// Wrapper around a compiled WebAssembly module, which is potentially shared by
/// different WasmModuleObjects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompiledWasmModule {
    pub native_module_: shared_ptr<NativeModule, *mut NativeModule>,
    pub source_url_: string,
}

impl rt::Destroy for CompiledWasmModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompiledWasmModule) { CompiledWasmModule::dtor(this) }
}

impl CompiledWasmModule {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).native_module_ = shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_T_d58d3((*p1).native_module_);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).source_url_, &raw const (*p1).source_url_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::__Cr_dtor_8796b(&raw mut (*this).source_url_);
        shared_ptr::<NativeModule, *mut NativeModule>::dtor(&raw mut (*this).native_module_);
    }

    #[inline]
    pub unsafe fn source_url(this: *const Self) -> *const string { &raw const (*this).source_url_ }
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

/// *
/// Options that influence how a Wasm module is compiled. The compile-time
/// import options mirror those accepted by the JS `WebAssembly.Module`
/// constructor (`{ builtins, importedStringConstants }`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleObject_CompileOptions {
    /// Bitwise-or of `Builtins` values to enable as compile-time imports.
    pub builtins: i32,
    /// If non-null, enable imported string constants from the named module
    /// (e.g. "wasm:js/string-constants"). The string must be null-terminated and
    /// remain valid for the duration of the compile call.
    pub imported_string_constants_module: *const i8,
    /// If non-empty, associated with the module's script as its source URL, for
    /// use in stack traces and developer tooling. The string must remain valid
    /// for the duration of the compile call.
    pub source_url: basic_string_view<i8, char_traits_i8>,
}

/// Builtin compile-time imports, mirroring the strings accepted in the
/// `builtins` array of the JS `WebAssembly.Module` constructor options.
/// Combine values with bitwise-or to enable multiple builtins.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleObject_CompileOptions_Builtins {
    pub _empty: u8,
}

pub type WasmModuleObject_CompileOptions_Builtins_Enum = u32;
impl WasmModuleObject_CompileOptions_Builtins {
    pub const kNone: WasmModuleObject_CompileOptions_Builtins_Enum = 0;
    /// "js-string"
    pub const kJsString: WasmModuleObject_CompileOptions_Builtins_Enum = 1 << 0;
}

/// *
/// The V8 interface for WebAssembly streaming compilation. When streaming
/// compilation is initiated, V8 passes a {WasmStreaming} object to the embedder
/// such that the embedder can pass the input bytes for streaming compilation to
/// V8.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreaming {
    pub impl_: unique_ptr_WasmStreamingImpl,
}

impl WasmStreaming {
    pub const kTypeID: ManagedTypeId = managed_type_id::kWasmStreaming;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreaming_ModuleCachingInterface_vtable {
    pub GetWireBytes: unsafe fn(*const WasmStreaming_ModuleCachingInterface) -> __Cr_span_af3c9<u8, *const u8>,
    pub SetCachedCompiledModuleBytes:
        unsafe fn(*mut WasmStreaming_ModuleCachingInterface, __Cr_span_af3c9<u8, *const u8>) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreaming_ModuleCachingInterface {
    pub vptr: *const rt::Table,
}

pub static WasmStreaming_ModuleCachingInterface_VTABLE: rt::Const<(
    rt::VTable<WasmStreaming_ModuleCachingInterface_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStreaming_ModuleCachingInterface_vtable {
        GetWireBytes: |p0| rt::pure_virtual(),
        SetCachedCompiledModuleBytes: |p0, p1| rt::pure_virtual(),
    },
},));

impl WasmStreaming_ModuleCachingInterface {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const WasmStreaming_ModuleCachingInterface_VTABLE.0.0.slots as *const rt::Table }
    }
}

/// *
/// An interface for asynchronous WebAssembly module compilation, to be used e.g.
/// for implementing source phase imports.
/// Note: This interface is experimental and can change or be removed without
/// notice.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleCompilation {
    pub impl_: __Cr_unique_ptr_Impl_92705,
}

impl rt::Destroy for WasmModuleCompilation {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmModuleCompilation) { WasmModuleCompilation::dtor(this) }
}

/// *
/// The V8 interface for a WebAssembly memory map descriptor. This is an
/// experimental feature that may change and be removed without further
/// communication.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMemoryMapDescriptor {
    pub _empty: u8,
}
