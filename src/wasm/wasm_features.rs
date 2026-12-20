// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-features.cc, src/wasm/wasm-features.h

use crate::lib::algorithm::{__unwrap_iter_impl, equal};
use crate::lib::atomic::New_2;
use crate::lib::compare::{CmpUnspecifiedParam, eq_strong_ordering_2, strong_ordering};
use crate::lib::iterator::__wrap_iter;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::src::base::enum_set::{CompileTimeImportFlags, EnumSet};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::contexts::NativeContext;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WasmEnabledFeature {
    InstructionTracing,
    Shared,
    Fp16,
    MemoryControl,
    Wasmfx,
    CompilationHints,
    GrowableStacks,
    Stringref,
    ImportedStringsUtf8,
    AcquireRelease,
    CompactImports,
    CustomDescriptors,
    WideArithmetic,
    LegacyEh,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WasmDetectedFeature {
    InstructionTracing,
    Shared,
    Fp16,
    MemoryControl,
    Wasmfx,
    CompilationHints,
    GrowableStacks,
    Stringref,
    ImportedStringsUtf8,
    AcquireRelease,
    CompactImports,
    CustomDescriptors,
    WideArithmetic,
    LegacyEh,
    SharedMemory,
    Reftypes,
    Simd,
    Threads,
    ReturnCall,
    ExtendedConst,
    RelaxedSimd,
    Gc,
    ImportedStrings,
    TypedFuncref,
    MultiMemory,
    MultiValue,
    Memory64,
    BulkMemory,
    MutableGlobals,
    NonTrappingFloatToInt,
    SignExtensionOps,
    Jspi,
    Exnref,
    BranchHinting,
    GcAllocation,
}

/// Set of enabled features. This only includes features that have a flag.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmEnabledFeatures {
    pub base: EnumSet<WasmEnabledFeature>,
}

impl WasmEnabledFeatures {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: <EnumSet<WasmEnabledFeature>>::new() } }

    #[inline]
    pub unsafe fn has_acquire_release(self) -> bool { self.base.contains(WasmEnabledFeature::AcquireRelease) }

    #[inline]
    pub unsafe fn has_compact_imports(self) -> bool { self.base.contains(WasmEnabledFeature::CompactImports) }

    #[inline]
    pub unsafe fn has_compilation_hints(self) -> bool { self.base.contains(WasmEnabledFeature::CompilationHints) }

    #[inline]
    pub unsafe fn has_custom_descriptors(self) -> bool { self.base.contains(WasmEnabledFeature::CustomDescriptors) }

    #[inline]
    pub unsafe fn has_fp16(self) -> bool { self.base.contains(WasmEnabledFeature::Fp16) }

    #[inline]
    pub unsafe fn has_imported_strings_utf8(self) -> bool {
        self.base.contains(WasmEnabledFeature::ImportedStringsUtf8)
    }

    #[inline]
    pub unsafe fn has_instruction_tracing(self) -> bool { self.base.contains(WasmEnabledFeature::InstructionTracing) }

    #[inline]
    pub unsafe fn has_legacy_eh(self) -> bool { self.base.contains(WasmEnabledFeature::LegacyEh) }

    #[inline]
    pub unsafe fn has_memory_control(self) -> bool { self.base.contains(WasmEnabledFeature::MemoryControl) }

    #[inline]
    pub unsafe fn has_shared(self) -> bool { self.base.contains(WasmEnabledFeature::Shared) }

    #[inline]
    pub unsafe fn has_stringref(self) -> bool { self.base.contains(WasmEnabledFeature::Stringref) }

    #[inline]
    pub unsafe fn has_wasmfx(self) -> bool { self.base.contains(WasmEnabledFeature::Wasmfx) }

    #[inline]
    pub unsafe fn has_wide_arithmetic(self) -> bool { self.base.contains(WasmEnabledFeature::WideArithmetic) }

    #[inline]
    pub unsafe fn all() -> Self {
        Self { base: EnumSet::<WasmEnabledFeature, i32> { bits: 16383, _of: std::marker::PhantomData } }
    }

    #[inline]
    pub unsafe fn none() -> Self { Self::new() }
}

/// Set of detected features. This includes features that have a flag plus
/// features in FOREACH_WASM_NON_FLAG_FEATURE.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDetectedFeatures {
    pub base: EnumSet<WasmDetectedFeature, usize>,
}

impl WasmDetectedFeatures {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: EnumSet::<WasmDetectedFeature, usize>::new() } }

    /// Construct from an enum set.
    /// NOLINTNEXTLINE(runtime/explicit)
    #[inline]
    pub unsafe fn from_wasm_detected_feature(features: EnumSet<WasmDetectedFeature, usize>) -> Self {
        Self { base: features }
    }

    #[inline]
    pub unsafe fn add_branch_hinting(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::BranchHinting,
        );
    }

    #[inline]
    pub unsafe fn add_bulk_memory(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::BulkMemory,
        );
    }

    #[inline]
    pub unsafe fn add_compilation_hints(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::CompilationHints,
        );
    }

    #[inline]
    pub unsafe fn add_custom_descriptors(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::CustomDescriptors,
        );
    }

    #[inline]
    pub unsafe fn add_exnref(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::Exnref,
        );
    }

    #[inline]
    pub unsafe fn add_extended_const(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::ExtendedConst,
        );
    }

    #[inline]
    pub unsafe fn add_fp16(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::Fp16,
        );
    }

    #[inline]
    pub unsafe fn add_gc(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::Gc,
        );
    }

    #[inline]
    pub unsafe fn add_gc_allocation(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::GcAllocation,
        );
    }

    #[inline]
    pub unsafe fn add_imported_strings(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::ImportedStrings,
        );
    }

    #[inline]
    pub unsafe fn add_imported_strings_utf8(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::ImportedStringsUtf8,
        );
    }

    #[inline]
    pub unsafe fn add_legacy_eh(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::LegacyEh,
        );
    }

    #[inline]
    pub unsafe fn add_memory64(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::Memory64,
        );
    }

    #[inline]
    pub unsafe fn add_multi_memory(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::MultiMemory,
        );
    }

    #[inline]
    pub unsafe fn add_multi_value(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::MultiValue,
        );
    }

    #[inline]
    pub unsafe fn add_mutable_globals(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::MutableGlobals,
        );
    }

    #[inline]
    pub unsafe fn add_non_trapping_float_to_int(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::NonTrappingFloatToInt,
        );
    }

    #[inline]
    pub unsafe fn add_reftypes(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::Reftypes,
        );
    }

    #[inline]
    pub unsafe fn add_relaxed_simd(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::RelaxedSimd,
        );
    }

    #[inline]
    pub unsafe fn add_return_call(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::ReturnCall,
        );
    }

    #[inline]
    pub unsafe fn add_shared(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::Shared,
        );
    }

    #[inline]
    pub unsafe fn add_shared_memory(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::SharedMemory,
        );
    }

    #[inline]
    pub unsafe fn add_sign_extension_ops(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::SignExtensionOps,
        );
    }

    #[inline]
    pub unsafe fn add_simd(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::Simd,
        );
    }

    #[inline]
    pub unsafe fn add_stringref(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::Stringref,
        );
    }

    #[inline]
    pub unsafe fn add_threads(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::Threads,
        );
    }

    #[inline]
    pub unsafe fn add_typed_funcref(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::TypedFuncref,
        );
    }

    #[inline]
    pub unsafe fn add_wasmfx(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::Wasmfx,
        );
    }

    #[inline]
    pub unsafe fn add_wide_arithmetic(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::WideArithmetic,
        );
    }

    #[inline]
    pub unsafe fn has_exnref(self) -> bool { self.base.contains(WasmDetectedFeature::Exnref) }

    #[inline]
    pub unsafe fn has_gc(self) -> bool { self.base.contains(WasmDetectedFeature::Gc) }

    #[inline]
    pub unsafe fn has_imported_strings(self) -> bool { self.base.contains(WasmDetectedFeature::ImportedStrings) }

    #[inline]
    pub unsafe fn has_imported_strings_utf8(self) -> bool {
        self.base.contains(WasmDetectedFeature::ImportedStringsUtf8)
    }

    #[inline]
    pub unsafe fn has_legacy_eh(self) -> bool { self.base.contains(WasmDetectedFeature::LegacyEh) }

    #[inline]
    pub unsafe fn has_relaxed_simd(self) -> bool { self.base.contains(WasmDetectedFeature::RelaxedSimd) }

    #[inline]
    pub unsafe fn has_shared(self) -> bool { self.base.contains(WasmDetectedFeature::Shared) }

    #[inline]
    pub unsafe fn has_simd(self) -> bool { self.base.contains(WasmDetectedFeature::Simd) }

    #[inline]
    pub unsafe fn has_stringref(self) -> bool { self.base.contains(WasmDetectedFeature::Stringref) }

    #[inline]
    pub unsafe fn has_typed_funcref(self) -> bool { self.base.contains(WasmDetectedFeature::TypedFuncref) }
}

rt::forward!(WasmDetectedFeatures as New_2: new() -> Self = Self::new);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompileTimeImport {
    JsString,
    StringConstants,
    TextEncoder,
    TextDecoder,
    JsPrototypes,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileTimeImports {
    pub bits: CompileTimeImportFlags,
    pub constants_module: string,
}

impl CompileTimeImports {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).constants_module); }

    #[inline]
    pub unsafe fn new() -> Self { Self { bits: CompileTimeImportFlags::new(), constants_module: string::new() } }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { bits: (*other).bits, constants_module: string::new_copy(&raw const (*other).constants_module) }
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).bits = CompileTimeImportFlags::new();
        (*this).constants_module = string::new();
        Self::assign_move(this, other);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).bits = (*other).bits;
        string::assign_move(&raw mut (*this).constants_module, &raw mut (*other).constants_module);
        this
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).bits.empty() }

    #[inline]
    pub unsafe fn has_string_constants(this: *const Self, name: span<u8, *const u8>) -> bool {
        (*this).bits.contains(CompileTimeImport::StringConstants)
            && string::size(&raw const (*this).constants_module) == name.size()
            && equal::<
                __wrap_iter<*const u8>,
                __wrap_iter<*const i8>,
                *const u8,
                *const i8,
                __unwrap_iter_impl<__wrap_iter<*const u8>>,
                __unwrap_iter_impl<__wrap_iter<*const i8>>,
            >(name.begin(), name.end(), string::begin(&raw const (*this).constants_module))
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, imp: CompileTimeImport) -> bool { (*this).bits.contains(imp) }

    #[inline]
    pub unsafe fn cmp(this: *const Self, other: *const Self) -> strong_ordering {
        let cmp = (*this).bits.cmp((*other).bits);
        if !eq_strong_ordering_2(cmp, CmpUnspecifiedParam { _empty: 0 }) {
            return cmp;
        }
        let cmp = crate::lib::string::cmp(&raw const (*this).constants_module, &raw const (*other).constants_module);
        if !eq_strong_ordering_2(cmp, CmpUnspecifiedParam { _empty: 0 }) {
            return cmp;
        }
        strong_ordering::EQUAL
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, imp: CompileTimeImport) {
        CompileTimeImportFlags::add(&raw mut (*this).bits, imp);
    }

    #[inline]
    pub unsafe fn constants_module_mut(this: *mut Self) -> *mut string { &raw mut (*this).constants_module }

    #[inline]
    pub unsafe fn constants_module(this: *const Self) -> *const string { &raw const (*this).constants_module }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> CompileTimeImportFlags { (*this).bits }
}

impl rt::Destroy for CompileTimeImports {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompileTimeImports) { CompileTimeImports::destroy(this) }
}

impl WasmEnabledFeatures {
    /// Retuns optional features that are enabled by flags, plus features that are
    /// not enabled by a flag and are always on.
    pub unsafe fn from_flags() -> Self {
        let mut features = Self::none();
        if !FlagValues::WASM_JITLESS.to_bool() && V8_FLAGS.wasm_instruction_tracing.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::InstructionTracing);
        }
        if !FlagValues::WASM_JITLESS.to_bool() && V8_FLAGS.wasm_shared.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::Shared);
        }
        if !FlagValues::WASM_JITLESS.to_bool() && V8_FLAGS.wasm_fp16.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::Fp16);
        }
        if !FlagValues::WASM_JITLESS.to_bool() && V8_FLAGS.wasm_memory_control.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::MemoryControl);
        }
        if !FlagValues::WASM_JITLESS.to_bool() && V8_FLAGS.wasm_wasmfx.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::Wasmfx);
        }
        if !FlagValues::WASM_JITLESS.to_bool() && V8_FLAGS.wasm_compilation_hints.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::CompilationHints);
        }
        if !FlagValues::WASM_JITLESS.to_bool() && V8_FLAGS.wasm_growable_stacks.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::GrowableStacks);
        }
        if !FlagValues::WASM_JITLESS.to_bool() && V8_FLAGS.wasm_stringref.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::Stringref);
        }
        if !FlagValues::WASM_JITLESS.to_bool() && V8_FLAGS.wasm_imported_strings_utf8.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::ImportedStringsUtf8);
        }
        if !FlagValues::WASM_JITLESS.to_bool() && V8_FLAGS.wasm_acquire_release.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::AcquireRelease);
        }
        if !FlagValues::WASM_JITLESS.to_bool() && V8_FLAGS.wasm_compact_imports.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::CompactImports);
        }
        if !FlagValues::WASM_JITLESS.to_bool() && V8_FLAGS.wasm_custom_descriptors.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::CustomDescriptors);
        }
        if !FlagValues::WASM_JITLESS.to_bool() && V8_FLAGS.wasm_wide_arithmetic.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::WideArithmetic);
        }
        if !FlagValues::WASM_JITLESS.to_bool() && V8_FLAGS.wasm_legacy_eh.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::LegacyEh);
        }
        features
    }

    pub unsafe fn from_isolate(isolate: *mut Isolate) -> Self {
        Self::from_context(isolate, DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)))
    }

    pub unsafe fn from_context(isolate: *mut Isolate, context: DirectHandle<NativeContext>) -> Self {
        let mut features = Self::from_flags();
        if !FlagValues::WASM_JITLESS.to_bool() && Isolate::is_wasm_custom_descriptors_enabled(isolate, context) {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::CustomDescriptors);
        }
        // This space intentionally left blank for future Wasm origin trials.
        features
    }
}
