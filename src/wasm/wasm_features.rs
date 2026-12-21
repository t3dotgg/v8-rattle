// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-features.cc, src/wasm/wasm-features.h

use std::marker::PhantomData;
use crate::lib::algorithm::{__unwrap_iter_impl, equal};
use crate::lib::atomic::New_3;
use crate::lib::compare::{CmpUnspecifiedParam, eq_strong_ordering_2, strong_ordering};
use crate::lib::iterator::__wrap_iter;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::src::base::enum_set::{CompileTimeImportFlags, EnumSet};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::contexts::NativeContext;
use rt::{Place as _, Ptr, Text as _};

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

rt::derives!(WasmEnabledFeatures, base: EnumSet<WasmEnabledFeature>);

impl WasmEnabledFeatures {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: <EnumSet<WasmEnabledFeature>>::new() } }

    #[inline]
    pub unsafe fn has_acquire_release(self) -> bool { self.contains(WasmEnabledFeature::AcquireRelease) }

    #[inline]
    pub unsafe fn has_compact_imports(self) -> bool { self.contains(WasmEnabledFeature::CompactImports) }

    #[inline]
    pub unsafe fn has_compilation_hints(self) -> bool { self.contains(WasmEnabledFeature::CompilationHints) }

    #[inline]
    pub unsafe fn has_custom_descriptors(self) -> bool { self.contains(WasmEnabledFeature::CustomDescriptors) }

    #[inline]
    pub unsafe fn has_fp16(self) -> bool { self.contains(WasmEnabledFeature::Fp16) }

    #[inline]
    pub unsafe fn has_imported_strings_utf8(self) -> bool { self.contains(WasmEnabledFeature::ImportedStringsUtf8) }

    #[inline]
    pub unsafe fn has_instruction_tracing(self) -> bool { self.contains(WasmEnabledFeature::InstructionTracing) }

    #[inline]
    pub unsafe fn has_legacy_eh(self) -> bool { self.contains(WasmEnabledFeature::LegacyEh) }

    #[inline]
    pub unsafe fn has_memory_control(self) -> bool { self.contains(WasmEnabledFeature::MemoryControl) }

    #[inline]
    pub unsafe fn has_shared(self) -> bool { self.contains(WasmEnabledFeature::Shared) }

    #[inline]
    pub unsafe fn has_stringref(self) -> bool { self.contains(WasmEnabledFeature::Stringref) }

    #[inline]
    pub unsafe fn has_wasmfx(self) -> bool { self.contains(WasmEnabledFeature::Wasmfx) }

    #[inline]
    pub unsafe fn has_wide_arithmetic(self) -> bool { self.contains(WasmEnabledFeature::WideArithmetic) }

    #[inline]
    pub unsafe fn all() -> Self { Self { base: EnumSet::<WasmEnabledFeature, i32> { bits: 16383, _of: PhantomData } } }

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

rt::derives!(WasmDetectedFeatures, base: EnumSet<WasmDetectedFeature, usize>);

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
    pub unsafe fn add_branch_hinting(&self) { self.add(WasmDetectedFeature::BranchHinting); }

    #[inline]
    pub unsafe fn add_bulk_memory(&self) { self.add(WasmDetectedFeature::BulkMemory); }

    #[inline]
    pub unsafe fn add_compilation_hints(&self) { self.add(WasmDetectedFeature::CompilationHints); }

    #[inline]
    pub unsafe fn add_custom_descriptors(&self) { self.add(WasmDetectedFeature::CustomDescriptors); }

    #[inline]
    pub unsafe fn add_exnref(&self) { self.add(WasmDetectedFeature::Exnref); }

    #[inline]
    pub unsafe fn add_extended_const(&self) { self.add(WasmDetectedFeature::ExtendedConst); }

    #[inline]
    pub unsafe fn add_fp16(&self) { self.add(WasmDetectedFeature::Fp16); }

    #[inline]
    pub unsafe fn add_gc(&self) { self.add(WasmDetectedFeature::Gc); }

    #[inline]
    pub unsafe fn add_gc_allocation(&self) { self.add(WasmDetectedFeature::GcAllocation); }

    #[inline]
    pub unsafe fn add_imported_strings(&self) { self.add(WasmDetectedFeature::ImportedStrings); }

    #[inline]
    pub unsafe fn add_imported_strings_utf8(&self) { self.add(WasmDetectedFeature::ImportedStringsUtf8); }

    #[inline]
    pub unsafe fn add_legacy_eh(&self) { self.add(WasmDetectedFeature::LegacyEh); }

    #[inline]
    pub unsafe fn add_memory64(&self) { self.add(WasmDetectedFeature::Memory64); }

    #[inline]
    pub unsafe fn add_multi_memory(&self) { self.add(WasmDetectedFeature::MultiMemory); }

    #[inline]
    pub unsafe fn add_multi_value(&self) { self.add(WasmDetectedFeature::MultiValue); }

    #[inline]
    pub unsafe fn add_mutable_globals(&self) { self.add(WasmDetectedFeature::MutableGlobals); }

    #[inline]
    pub unsafe fn add_non_trapping_float_to_int(&self) { self.add(WasmDetectedFeature::NonTrappingFloatToInt); }

    #[inline]
    pub unsafe fn add_reftypes(&self) { self.add(WasmDetectedFeature::Reftypes); }

    #[inline]
    pub unsafe fn add_relaxed_simd(&self) { self.add(WasmDetectedFeature::RelaxedSimd); }

    #[inline]
    pub unsafe fn add_return_call(&self) { self.add(WasmDetectedFeature::ReturnCall); }

    #[inline]
    pub unsafe fn add_shared(&self) { self.add(WasmDetectedFeature::Shared); }

    #[inline]
    pub unsafe fn add_shared_memory(&self) { self.add(WasmDetectedFeature::SharedMemory); }

    #[inline]
    pub unsafe fn add_sign_extension_ops(&self) { self.add(WasmDetectedFeature::SignExtensionOps); }

    #[inline]
    pub unsafe fn add_simd(&self) { self.add(WasmDetectedFeature::Simd); }

    #[inline]
    pub unsafe fn add_stringref(&self) { self.add(WasmDetectedFeature::Stringref); }

    #[inline]
    pub unsafe fn add_threads(&self) { self.add(WasmDetectedFeature::Threads); }

    #[inline]
    pub unsafe fn add_typed_funcref(&self) { self.add(WasmDetectedFeature::TypedFuncref); }

    #[inline]
    pub unsafe fn add_wasmfx(&self) { self.add(WasmDetectedFeature::Wasmfx); }

    #[inline]
    pub unsafe fn add_wide_arithmetic(&self) { self.add(WasmDetectedFeature::WideArithmetic); }

    #[inline]
    pub unsafe fn has_exnref(self) -> bool { self.contains(WasmDetectedFeature::Exnref) }

    #[inline]
    pub unsafe fn has_gc(self) -> bool { self.contains(WasmDetectedFeature::Gc) }

    #[inline]
    pub unsafe fn has_imported_strings(self) -> bool { self.contains(WasmDetectedFeature::ImportedStrings) }

    #[inline]
    pub unsafe fn has_imported_strings_utf8(self) -> bool { self.contains(WasmDetectedFeature::ImportedStringsUtf8) }

    #[inline]
    pub unsafe fn has_legacy_eh(self) -> bool { self.contains(WasmDetectedFeature::LegacyEh) }

    #[inline]
    pub unsafe fn has_relaxed_simd(self) -> bool { self.contains(WasmDetectedFeature::RelaxedSimd) }

    #[inline]
    pub unsafe fn has_shared(self) -> bool { self.contains(WasmDetectedFeature::Shared) }

    #[inline]
    pub unsafe fn has_simd(self) -> bool { self.contains(WasmDetectedFeature::Simd) }

    #[inline]
    pub unsafe fn has_stringref(self) -> bool { self.contains(WasmDetectedFeature::Stringref) }

    #[inline]
    pub unsafe fn has_typed_funcref(self) -> bool { self.contains(WasmDetectedFeature::TypedFuncref) }
}

rt::forward!(WasmDetectedFeatures as New_3: new() -> Self = Self::new);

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
    pub unsafe fn destroy(&self) { self.constants_module.destroy(); }

    #[inline]
    pub unsafe fn new() -> Self { Self { bits: CompileTimeImportFlags::new(), constants_module: string::new() } }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { bits: other.bits, constants_module: string::new_copy(other.constants_module.p()) }
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().bits = CompileTimeImportFlags::new();
        self.m().constants_module = string::new();
        self.assign_move(other);
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().bits = other.bits;
        self.constants_module.assign_move(other.constants_module.p());
        self.p()
    }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.bits.empty() }

    #[inline]
    pub unsafe fn has_string_constants(&self, name: span<u8>) -> bool {
        self.bits.contains(CompileTimeImport::StringConstants)
            && self.constants_module.size() == name.size()
            && equal::<
                _,
                _,
                Ptr<u8>,
                _,
                __unwrap_iter_impl<__wrap_iter<Ptr<u8>>>,
                __unwrap_iter_impl<__wrap_iter<Ptr<i8>>>,
            >(name.begin(), name.end(), self.constants_module.begin())
    }

    #[inline]
    pub unsafe fn contains(&self, imp: CompileTimeImport) -> bool { self.bits.contains(imp) }

    #[inline]
    pub unsafe fn cmp(&self, other: Ptr<Self>) -> strong_ordering {
        let cmp = self.bits.cmp(other.bits);
        if !eq_strong_ordering_2(cmp, CmpUnspecifiedParam { _empty: 0 }) {
            return cmp;
        }
        let cmp = crate::lib::string::cmp(self.constants_module.p(), other.constants_module.p());
        if !eq_strong_ordering_2(cmp, CmpUnspecifiedParam { _empty: 0 }) {
            return cmp;
        }
        strong_ordering::EQUAL
    }

    #[inline]
    pub unsafe fn add(&self, imp: CompileTimeImport) { self.bits.add(imp); }

    #[inline]
    pub unsafe fn constants_module_mut(&self) -> Ptr<string> { self.constants_module.p() }

    #[inline]
    pub unsafe fn constants_module(&self) -> Ptr<string> { self.constants_module.p() }

    #[inline]
    pub unsafe fn flags(&self) -> CompileTimeImportFlags { self.bits }
}

impl rt::Destroy for CompileTimeImports {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompileTimeImports) { CompileTimeImports::destroy(&*this) }
}

impl WasmEnabledFeatures {
    /// Retuns optional features that are enabled by flags, plus features that are
    /// not enabled by a flag and are always on.
    pub unsafe fn from_flags() -> Self {
        let features = Self::none();
        if !FlagValues::WASM_JITLESS.to_value() && V8_FLAGS.wasm_instruction_tracing.to_value() {
            features.add(WasmEnabledFeature::InstructionTracing);
        }
        if !FlagValues::WASM_JITLESS.to_value() && V8_FLAGS.wasm_shared.to_value() {
            features.add(WasmEnabledFeature::Shared);
        }
        if !FlagValues::WASM_JITLESS.to_value() && V8_FLAGS.wasm_fp16.to_value() {
            features.add(WasmEnabledFeature::Fp16);
        }
        if !FlagValues::WASM_JITLESS.to_value() && V8_FLAGS.wasm_memory_control.to_value() {
            features.add(WasmEnabledFeature::MemoryControl);
        }
        if !FlagValues::WASM_JITLESS.to_value() && V8_FLAGS.wasm_wasmfx.to_value() {
            features.add(WasmEnabledFeature::Wasmfx);
        }
        if !FlagValues::WASM_JITLESS.to_value() && V8_FLAGS.wasm_compilation_hints.to_value() {
            features.add(WasmEnabledFeature::CompilationHints);
        }
        if !FlagValues::WASM_JITLESS.to_value() && V8_FLAGS.wasm_growable_stacks.to_value() {
            features.add(WasmEnabledFeature::GrowableStacks);
        }
        if !FlagValues::WASM_JITLESS.to_value() && V8_FLAGS.wasm_stringref.to_value() {
            features.add(WasmEnabledFeature::Stringref);
        }
        if !FlagValues::WASM_JITLESS.to_value() && V8_FLAGS.wasm_imported_strings_utf8.to_value() {
            features.add(WasmEnabledFeature::ImportedStringsUtf8);
        }
        if !FlagValues::WASM_JITLESS.to_value() && V8_FLAGS.wasm_acquire_release.to_value() {
            features.add(WasmEnabledFeature::AcquireRelease);
        }
        if !FlagValues::WASM_JITLESS.to_value() && V8_FLAGS.wasm_compact_imports.to_value() {
            features.add(WasmEnabledFeature::CompactImports);
        }
        if !FlagValues::WASM_JITLESS.to_value() && V8_FLAGS.wasm_custom_descriptors.to_value() {
            features.add(WasmEnabledFeature::CustomDescriptors);
        }
        if !FlagValues::WASM_JITLESS.to_value() && V8_FLAGS.wasm_wide_arithmetic.to_value() {
            features.add(WasmEnabledFeature::WideArithmetic);
        }
        if !FlagValues::WASM_JITLESS.to_value() && V8_FLAGS.wasm_legacy_eh.to_value() {
            features.add(WasmEnabledFeature::LegacyEh);
        }
        features
    }

    pub unsafe fn from_isolate(isolate: Ptr<Isolate>) -> Self {
        Self::from_context(isolate, DirectHandle::from_handle(isolate.native_context()))
    }

    pub unsafe fn from_context(isolate: Ptr<Isolate>, context: DirectHandle<NativeContext>) -> Self {
        let features = Self::from_flags();
        if !FlagValues::WASM_JITLESS.to_value() && isolate.is_wasm_custom_descriptors_enabled(context) {
            features.add(WasmEnabledFeature::CustomDescriptors);
        }
        // This space intentionally left blank for future Wasm origin trials.
        features
    }
}
