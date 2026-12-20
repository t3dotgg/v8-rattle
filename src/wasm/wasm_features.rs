// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-features.cc, src/wasm/wasm-features.h

use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::string;
use crate::lib::algorithm::{__unwrap_iter_impl, equal};
use crate::lib::compare::{CmpUnspecifiedParam, eq_strong_ordering_2, strong_ordering};
use crate::lib::iterator::__wrap_iter;
use crate::lib::span::span;
use crate::lib::string::basic_string;
use crate::src::base::enum_set::{EnumSet, New};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::contexts::NativeContext;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WasmEnabledFeature {
    instruction_tracing,
    shared,
    fp16,
    memory_control,
    wasmfx,
    compilation_hints,
    growable_stacks,
    stringref,
    imported_strings_utf8,
    acquire_release,
    compact_imports,
    custom_descriptors,
    wide_arithmetic,
    legacy_eh,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WasmDetectedFeature {
    instruction_tracing,
    shared,
    fp16,
    memory_control,
    wasmfx,
    compilation_hints,
    growable_stacks,
    stringref,
    imported_strings_utf8,
    acquire_release,
    compact_imports,
    custom_descriptors,
    wide_arithmetic,
    legacy_eh,
    shared_memory,
    reftypes,
    simd,
    threads,
    return_call,
    extended_const,
    relaxed_simd,
    gc,
    imported_strings,
    typed_funcref,
    multi_memory,
    multi_value,
    memory64,
    bulk_memory,
    mutable_globals,
    non_trapping_float_to_int,
    sign_extension_ops,
    jspi,
    exnref,
    branch_hinting,
    gc_allocation,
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
    pub unsafe fn has_acquire_release(self) -> bool { self.base.contains_2(WasmEnabledFeature::acquire_release) }

    #[inline]
    pub unsafe fn has_compact_imports(self) -> bool { self.base.contains_2(WasmEnabledFeature::compact_imports) }

    #[inline]
    pub unsafe fn has_compilation_hints(self) -> bool { self.base.contains_2(WasmEnabledFeature::compilation_hints) }

    #[inline]
    pub unsafe fn has_custom_descriptors(self) -> bool { self.base.contains_2(WasmEnabledFeature::custom_descriptors) }

    #[inline]
    pub unsafe fn has_fp16(self) -> bool { self.base.contains_2(WasmEnabledFeature::fp16) }

    #[inline]
    pub unsafe fn has_imported_strings_utf8(self) -> bool {
        self.base.contains_2(WasmEnabledFeature::imported_strings_utf8)
    }

    #[inline]
    pub unsafe fn has_instruction_tracing(self) -> bool {
        self.base.contains_2(WasmEnabledFeature::instruction_tracing)
    }

    #[inline]
    pub unsafe fn has_legacy_eh(self) -> bool { self.base.contains_2(WasmEnabledFeature::legacy_eh) }

    #[inline]
    pub unsafe fn has_memory_control(self) -> bool { self.base.contains_2(WasmEnabledFeature::memory_control) }

    #[inline]
    pub unsafe fn has_shared(self) -> bool { self.base.contains_2(WasmEnabledFeature::shared) }

    #[inline]
    pub unsafe fn has_stringref(self) -> bool { self.base.contains_2(WasmEnabledFeature::stringref) }

    #[inline]
    pub unsafe fn has_wasmfx(self) -> bool { self.base.contains_2(WasmEnabledFeature::wasmfx) }

    #[inline]
    pub unsafe fn has_wide_arithmetic(self) -> bool { self.base.contains_2(WasmEnabledFeature::wide_arithmetic) }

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
    pub unsafe fn new() -> Self { Self { base: EnumSet::<WasmDetectedFeature, usize>::new_wasm_detected_feature() } }

    /// Construct from an enum set.
    /// NOLINTNEXTLINE(runtime/explicit)
    #[inline]
    pub unsafe fn from_wasm_detected_feature(features: EnumSet<WasmDetectedFeature, usize>) -> Self {
        Self { base: features }
    }

    #[inline]
    pub unsafe fn add_branch_hinting(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::branch_hinting,
        );
    }

    #[inline]
    pub unsafe fn add_bulk_memory(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::bulk_memory,
        );
    }

    #[inline]
    pub unsafe fn add_compilation_hints(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::compilation_hints,
        );
    }

    #[inline]
    pub unsafe fn add_custom_descriptors(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::custom_descriptors,
        );
    }

    #[inline]
    pub unsafe fn add_exnref(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::exnref,
        );
    }

    #[inline]
    pub unsafe fn add_extended_const(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::extended_const,
        );
    }

    #[inline]
    pub unsafe fn add_fp16(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::fp16,
        );
    }

    #[inline]
    pub unsafe fn add_gc(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::gc,
        );
    }

    #[inline]
    pub unsafe fn add_gc_allocation(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::gc_allocation,
        );
    }

    #[inline]
    pub unsafe fn add_imported_strings(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::imported_strings,
        );
    }

    #[inline]
    pub unsafe fn add_imported_strings_utf8(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::imported_strings_utf8,
        );
    }

    #[inline]
    pub unsafe fn add_legacy_eh(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::legacy_eh,
        );
    }

    #[inline]
    pub unsafe fn add_memory64(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::memory64,
        );
    }

    #[inline]
    pub unsafe fn add_multi_memory(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::multi_memory,
        );
    }

    #[inline]
    pub unsafe fn add_multi_value(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::multi_value,
        );
    }

    #[inline]
    pub unsafe fn add_mutable_globals(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::mutable_globals,
        );
    }

    #[inline]
    pub unsafe fn add_non_trapping_float_to_int(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::non_trapping_float_to_int,
        );
    }

    #[inline]
    pub unsafe fn add_reftypes(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::reftypes,
        );
    }

    #[inline]
    pub unsafe fn add_relaxed_simd(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::relaxed_simd,
        );
    }

    #[inline]
    pub unsafe fn add_return_call(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::return_call,
        );
    }

    #[inline]
    pub unsafe fn add_shared(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::shared,
        );
    }

    #[inline]
    pub unsafe fn add_shared_memory(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::shared_memory,
        );
    }

    #[inline]
    pub unsafe fn add_sign_extension_ops(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::sign_extension_ops,
        );
    }

    #[inline]
    pub unsafe fn add_simd(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::simd,
        );
    }

    #[inline]
    pub unsafe fn add_stringref(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::stringref,
        );
    }

    #[inline]
    pub unsafe fn add_threads(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::threads,
        );
    }

    #[inline]
    pub unsafe fn add_typed_funcref(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::typed_funcref,
        );
    }

    #[inline]
    pub unsafe fn add_wasmfx(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::wasmfx,
        );
    }

    #[inline]
    pub unsafe fn add_wide_arithmetic(this: *mut Self) {
        EnumSet::<WasmDetectedFeature, usize>::add_wasm_detected_feature(
            this as *mut EnumSet<WasmDetectedFeature, usize>,
            WasmDetectedFeature::wide_arithmetic,
        );
    }

    #[inline]
    pub unsafe fn has_exnref(self) -> bool { self.base.contains(WasmDetectedFeature::exnref) }

    #[inline]
    pub unsafe fn has_gc(self) -> bool { self.base.contains(WasmDetectedFeature::gc) }

    #[inline]
    pub unsafe fn has_imported_strings(self) -> bool { self.base.contains(WasmDetectedFeature::imported_strings) }

    #[inline]
    pub unsafe fn has_imported_strings_utf8(self) -> bool {
        self.base.contains(WasmDetectedFeature::imported_strings_utf8)
    }

    #[inline]
    pub unsafe fn has_legacy_eh(self) -> bool { self.base.contains(WasmDetectedFeature::legacy_eh) }

    #[inline]
    pub unsafe fn has_relaxed_simd(self) -> bool { self.base.contains(WasmDetectedFeature::relaxed_simd) }

    #[inline]
    pub unsafe fn has_shared(self) -> bool { self.base.contains(WasmDetectedFeature::shared) }

    #[inline]
    pub unsafe fn has_simd(self) -> bool { self.base.contains(WasmDetectedFeature::simd) }

    #[inline]
    pub unsafe fn has_stringref(self) -> bool { self.base.contains(WasmDetectedFeature::stringref) }

    #[inline]
    pub unsafe fn has_typed_funcref(self) -> bool { self.base.contains(WasmDetectedFeature::typed_funcref) }
}

impl New for WasmDetectedFeatures {
    #[inline(always)]
    unsafe fn new() -> Self { WasmDetectedFeatures::new() }
}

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
    pub bits: EnumSet<CompileTimeImport>,
    pub constants_module: basic_string<i8>,
}

impl CompileTimeImports {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).constants_module); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).bits = <EnumSet<CompileTimeImport>>::new();
        <basic_string<i8>>::construct(&raw mut (*this).constants_module);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        (*this).bits = (*other).bits;
        <basic_string<i8>>::construct_copy(&raw mut (*this).constants_module, &raw const (*other).constants_module);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).bits = <EnumSet<CompileTimeImport>>::new();
        <basic_string<i8>>::construct(&raw mut (*this).constants_module);
        Self::assign_move(this, other);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).bits = (*other).bits;
        <basic_string<i8>>::assign_move(&raw mut (*this).constants_module, &raw mut (*other).constants_module);
        this
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).bits.empty_2() }

    #[inline]
    pub unsafe fn has_string_constants(this: *const Self, name: span<u8, *const u8>) -> bool {
        (*this).bits.contains_2(CompileTimeImport::StringConstants)
            && <basic_string<i8>>::size(&raw const (*this).constants_module) == name.size()
            && equal::<
                __wrap_iter<*const u8>,
                __wrap_iter<*const i8>,
                *const u8,
                *const i8,
                __unwrap_iter_impl<__wrap_iter<*const u8>>,
                __unwrap_iter_impl<__wrap_iter<*const i8>>,
            >(
                name.begin(), name.end(), <basic_string<i8>>::begin_const(&raw const (*this).constants_module)
            )
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, imp: CompileTimeImport) -> bool { (*this).bits.contains_2(imp) }

    #[inline]
    pub unsafe fn cmp(this: *const Self, other: *const Self) -> strong_ordering {
        let cmp = (*this).bits.cmp((*other).bits);
        if !eq_strong_ordering_2(cmp, CmpUnspecifiedParam { _empty: 0 }) {
            return cmp;
        }
        let cmp = string::cmp(&raw const (*this).constants_module, &raw const (*other).constants_module);
        if !eq_strong_ordering_2(cmp, CmpUnspecifiedParam { _empty: 0 }) {
            return cmp;
        }
        strong_ordering::EQUAL
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, imp: CompileTimeImport) {
        <EnumSet<CompileTimeImport>>::add(&raw mut (*this).bits, imp);
    }

    #[inline]
    pub unsafe fn constants_module(this: *mut Self) -> *mut basic_string<i8> { &raw mut (*this).constants_module }

    #[inline]
    pub unsafe fn constants_module_const(this: *const Self) -> *const basic_string<i8> {
        &raw const (*this).constants_module
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> EnumSet<CompileTimeImport> { (*this).bits }
}

impl rt::Destroy for CompileTimeImports {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompileTimeImports) { CompileTimeImports::destroy(this) }
}

impl ConstructCopy<*mut CompileTimeImports, 0, (), (), (), (), (), (), (), (), (), (), 0> for CompileTimeImports {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *mut Self) { CompileTimeImports::construct_move(this, other) }
}

impl WasmEnabledFeatures {
    /// Retuns optional features that are enabled by flags, plus features that are
    /// not enabled by a flag and are always on.
    pub unsafe fn from_flags() -> Self {
        let mut features = Self::none();
        if !FlagValues::WASM_JITLESS.to_bool() && (*V8_FLAGS.p()).wasm_instruction_tracing.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::instruction_tracing);
        }
        if !FlagValues::WASM_JITLESS.to_bool() && (*V8_FLAGS.p()).wasm_shared.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::shared);
        }
        if !FlagValues::WASM_JITLESS.to_bool() && (*V8_FLAGS.p()).wasm_fp16.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::fp16);
        }
        if !FlagValues::WASM_JITLESS.to_bool() && (*V8_FLAGS.p()).wasm_memory_control.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::memory_control);
        }
        if !FlagValues::WASM_JITLESS.to_bool() && (*V8_FLAGS.p()).wasm_wasmfx.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::wasmfx);
        }
        if !FlagValues::WASM_JITLESS.to_bool() && (*V8_FLAGS.p()).wasm_compilation_hints.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::compilation_hints);
        }
        if !FlagValues::WASM_JITLESS.to_bool() && (*V8_FLAGS.p()).wasm_growable_stacks.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::growable_stacks);
        }
        if !FlagValues::WASM_JITLESS.to_bool() && (*V8_FLAGS.p()).wasm_stringref.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::stringref);
        }
        if !FlagValues::WASM_JITLESS.to_bool() && (*V8_FLAGS.p()).wasm_imported_strings_utf8.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::imported_strings_utf8);
        }
        if !FlagValues::WASM_JITLESS.to_bool() && (*V8_FLAGS.p()).wasm_acquire_release.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::acquire_release);
        }
        if !FlagValues::WASM_JITLESS.to_bool() && (*V8_FLAGS.p()).wasm_compact_imports.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::compact_imports);
        }
        if !FlagValues::WASM_JITLESS.to_bool() && (*V8_FLAGS.p()).wasm_custom_descriptors.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::custom_descriptors);
        }
        if !FlagValues::WASM_JITLESS.to_bool() && (*V8_FLAGS.p()).wasm_wide_arithmetic.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::wide_arithmetic);
        }
        if !FlagValues::WASM_JITLESS.to_bool() && (*V8_FLAGS.p()).wasm_legacy_eh.to_bool() {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::legacy_eh);
        }
        features
    }

    pub unsafe fn from_isolate(isolate: *mut Isolate) -> Self {
        Self::from_context(isolate, DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)))
    }

    pub unsafe fn from_context(isolate: *mut Isolate, context: DirectHandle<NativeContext>) -> Self {
        let mut features = Self::from_flags();
        if !FlagValues::WASM_JITLESS.to_bool() && Isolate::is_wasm_custom_descriptors_enabled(isolate, context) {
            <EnumSet<WasmEnabledFeature>>::add(&raw mut features.base, WasmEnabledFeature::custom_descriptors);
        }
        // This space intentionally left blank for future Wasm origin trials.
        features
    }
}
