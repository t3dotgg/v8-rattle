// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-features.cc, src/wasm/wasm-features.h

use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696, strong_ordering,
};
use crate::lib::string::{op_cmp_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::src::base::enum_set::{CompileTimeImportFlags, EnumSet_WasmDetectedFeature_usize, EnumSet_WasmEnabledFeature};
use crate::src::copies::lib::__algorithm::equal::equal_ec43;
use crate::src::copies::lib::span::span_const_u8;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::DirectHandle_NativeContext;

impl WasmEnabledFeatures {
    // static
    pub unsafe fn FromFlags() -> Self {
        let mut features = Self::None_();
        if !FlagValues::wasm_jitless.to_bool() && (*v8_flags.p()).wasm_instruction_tracing.to_bool() {
            EnumSet_WasmEnabledFeature::Add(&raw mut features.base, wasm_enabled_feature::instruction_tracing);
        }
        if !FlagValues::wasm_jitless.to_bool() && (*v8_flags.p()).wasm_shared.to_bool() {
            EnumSet_WasmEnabledFeature::Add(&raw mut features.base, wasm_enabled_feature::shared);
        }
        if !FlagValues::wasm_jitless.to_bool() && (*v8_flags.p()).wasm_fp16.to_bool() {
            EnumSet_WasmEnabledFeature::Add(&raw mut features.base, wasm_enabled_feature::fp16);
        }
        if !FlagValues::wasm_jitless.to_bool() && (*v8_flags.p()).wasm_memory_control.to_bool() {
            EnumSet_WasmEnabledFeature::Add(&raw mut features.base, wasm_enabled_feature::memory_control);
        }
        if !FlagValues::wasm_jitless.to_bool() && (*v8_flags.p()).wasm_wasmfx.to_bool() {
            EnumSet_WasmEnabledFeature::Add(&raw mut features.base, wasm_enabled_feature::wasmfx);
        }
        if !FlagValues::wasm_jitless.to_bool() && (*v8_flags.p()).wasm_compilation_hints.to_bool() {
            EnumSet_WasmEnabledFeature::Add(&raw mut features.base, wasm_enabled_feature::compilation_hints);
        }
        if !FlagValues::wasm_jitless.to_bool() && (*v8_flags.p()).wasm_growable_stacks.to_bool() {
            EnumSet_WasmEnabledFeature::Add(&raw mut features.base, wasm_enabled_feature::growable_stacks);
        }
        if !FlagValues::wasm_jitless.to_bool() && (*v8_flags.p()).wasm_stringref.to_bool() {
            EnumSet_WasmEnabledFeature::Add(&raw mut features.base, wasm_enabled_feature::stringref);
        }
        if !FlagValues::wasm_jitless.to_bool() && (*v8_flags.p()).wasm_imported_strings_utf8.to_bool() {
            EnumSet_WasmEnabledFeature::Add(&raw mut features.base, wasm_enabled_feature::imported_strings_utf8);
        }
        if !FlagValues::wasm_jitless.to_bool() && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            EnumSet_WasmEnabledFeature::Add(&raw mut features.base, wasm_enabled_feature::acquire_release);
        }
        if !FlagValues::wasm_jitless.to_bool() && (*v8_flags.p()).wasm_compact_imports.to_bool() {
            EnumSet_WasmEnabledFeature::Add(&raw mut features.base, wasm_enabled_feature::compact_imports);
        }
        if !FlagValues::wasm_jitless.to_bool() && (*v8_flags.p()).wasm_custom_descriptors.to_bool() {
            EnumSet_WasmEnabledFeature::Add(&raw mut features.base, wasm_enabled_feature::custom_descriptors);
        }
        if !FlagValues::wasm_jitless.to_bool() && (*v8_flags.p()).wasm_wide_arithmetic.to_bool() {
            EnumSet_WasmEnabledFeature::Add(&raw mut features.base, wasm_enabled_feature::wide_arithmetic);
        }
        if !FlagValues::wasm_jitless.to_bool() && (*v8_flags.p()).wasm_legacy_eh.to_bool() {
            EnumSet_WasmEnabledFeature::Add(&raw mut features.base, wasm_enabled_feature::legacy_eh);
        }
        features
    }

    // static
    pub unsafe fn FromIsolate(isolate: *mut Isolate) -> Self {
        Self::FromContext(isolate, DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate)))
    }

    // static
    pub unsafe fn FromContext(isolate: *mut Isolate, context: DirectHandle_NativeContext) -> Self {
        let mut features = Self::FromFlags();
        if !FlagValues::wasm_jitless.to_bool() && Isolate::IsWasmCustomDescriptorsEnabled(isolate, context) {
            EnumSet_WasmEnabledFeature::Add(&raw mut features.base, wasm_enabled_feature::custom_descriptors);
        }
        // This space intentionally left blank for future Wasm origin trials.
        features
    }
}

pub type WasmEnabledFeature = i32;
pub mod wasm_enabled_feature {
    pub const instruction_tracing: i32 = 0;
    pub const shared: i32 = 1;
    pub const fp16: i32 = 2;
    pub const memory_control: i32 = 3;
    pub const wasmfx: i32 = 4;
    pub const compilation_hints: i32 = 5;
    pub const growable_stacks: i32 = 6;
    pub const stringref: i32 = 7;
    pub const imported_strings_utf8: i32 = 8;
    pub const acquire_release: i32 = 9;
    pub const compact_imports: i32 = 10;
    pub const custom_descriptors: i32 = 11;
    pub const wide_arithmetic: i32 = 12;
    pub const legacy_eh: i32 = 13;
}

pub type WasmDetectedFeature = i32;
pub mod wasm_detected_feature {
    pub const instruction_tracing: i32 = 0;
    pub const shared: i32 = 1;
    pub const fp16: i32 = 2;
    pub const memory_control: i32 = 3;
    pub const wasmfx: i32 = 4;
    pub const compilation_hints: i32 = 5;
    pub const growable_stacks: i32 = 6;
    pub const stringref: i32 = 7;
    pub const imported_strings_utf8: i32 = 8;
    pub const acquire_release: i32 = 9;
    pub const compact_imports: i32 = 10;
    pub const custom_descriptors: i32 = 11;
    pub const wide_arithmetic: i32 = 12;
    pub const legacy_eh: i32 = 13;
    pub const shared_memory: i32 = 14;
    pub const reftypes: i32 = 15;
    pub const simd: i32 = 16;
    pub const threads: i32 = 17;
    pub const return_call: i32 = 18;
    pub const extended_const: i32 = 19;
    pub const relaxed_simd: i32 = 20;
    pub const gc: i32 = 21;
    pub const imported_strings: i32 = 22;
    pub const typed_funcref: i32 = 23;
    pub const multi_memory: i32 = 24;
    pub const multi_value: i32 = 25;
    pub const memory64: i32 = 26;
    pub const bulk_memory: i32 = 27;
    pub const mutable_globals: i32 = 28;
    pub const non_trapping_float_to_int: i32 = 29;
    pub const sign_extension_ops: i32 = 30;
    pub const jspi: i32 = 31;
    pub const exnref: i32 = 32;
    pub const branch_hinting: i32 = 33;
    pub const gc_allocation: i32 = 34;
}

// Set of enabled features. This only includes features that have a flag.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmEnabledFeatures {
    pub base: EnumSet_WasmEnabledFeature,
}

impl WasmEnabledFeatures {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: EnumSet_WasmEnabledFeature::new() } }

    #[inline]
    pub unsafe fn has_acquire_release(self) -> bool { self.base.contains(wasm_enabled_feature::acquire_release) }

    #[inline]
    pub unsafe fn has_compact_imports(self) -> bool { self.base.contains(wasm_enabled_feature::compact_imports) }

    #[inline]
    pub unsafe fn has_compilation_hints(self) -> bool { self.base.contains(wasm_enabled_feature::compilation_hints) }

    #[inline]
    pub unsafe fn has_custom_descriptors(self) -> bool { self.base.contains(wasm_enabled_feature::custom_descriptors) }

    #[inline]
    pub unsafe fn has_fp16(self) -> bool { self.base.contains(wasm_enabled_feature::fp16) }

    #[inline]
    pub unsafe fn has_imported_strings_utf8(self) -> bool {
        self.base.contains(wasm_enabled_feature::imported_strings_utf8)
    }

    #[inline]
    pub unsafe fn has_instruction_tracing(self) -> bool {
        self.base.contains(wasm_enabled_feature::instruction_tracing)
    }

    #[inline]
    pub unsafe fn has_legacy_eh(self) -> bool { self.base.contains(wasm_enabled_feature::legacy_eh) }

    #[inline]
    pub unsafe fn has_memory_control(self) -> bool { self.base.contains(wasm_enabled_feature::memory_control) }

    #[inline]
    pub unsafe fn has_shared(self) -> bool { self.base.contains(wasm_enabled_feature::shared) }

    #[inline]
    pub unsafe fn has_stringref(self) -> bool { self.base.contains(wasm_enabled_feature::stringref) }

    #[inline]
    pub unsafe fn has_wasmfx(self) -> bool { self.base.contains(wasm_enabled_feature::wasmfx) }

    #[inline]
    pub unsafe fn has_wide_arithmetic(self) -> bool { self.base.contains(wasm_enabled_feature::wide_arithmetic) }

    #[inline]
    pub unsafe fn All() -> Self { Self { base: EnumSet_WasmEnabledFeature { bits_: 16383 } } }

    #[inline]
    pub unsafe fn None_() -> Self { Self::new() }
}

// Set of detected features. This includes features that have a flag plus
// features in FOREACH_WASM_NON_FLAG_FEATURE.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDetectedFeatures {
    pub base: EnumSet_WasmDetectedFeature_usize,
}

impl WasmDetectedFeatures {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: EnumSet_WasmDetectedFeature_usize::new() } }

    // Construct from an enum set.
    // NOLINTNEXTLINE(runtime/explicit)
    #[inline]
    pub unsafe fn new_EnumSet_WasmDetectedFeature_usize(features: EnumSet_WasmDetectedFeature_usize) -> Self {
        Self { base: features }
    }

    #[inline]
    pub unsafe fn add_branch_hinting(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::branch_hinting,
        );
    }

    #[inline]
    pub unsafe fn add_bulk_memory(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::bulk_memory,
        );
    }

    #[inline]
    pub unsafe fn add_compilation_hints(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::compilation_hints,
        );
    }

    #[inline]
    pub unsafe fn add_custom_descriptors(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::custom_descriptors,
        );
    }

    #[inline]
    pub unsafe fn add_exnref(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::exnref,
        );
    }

    #[inline]
    pub unsafe fn add_extended_const(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::extended_const,
        );
    }

    #[inline]
    pub unsafe fn add_fp16(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::fp16,
        );
    }

    #[inline]
    pub unsafe fn add_gc(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::gc,
        );
    }

    #[inline]
    pub unsafe fn add_gc_allocation(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::gc_allocation,
        );
    }

    #[inline]
    pub unsafe fn add_imported_strings(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::imported_strings,
        );
    }

    #[inline]
    pub unsafe fn add_imported_strings_utf8(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::imported_strings_utf8,
        );
    }

    #[inline]
    pub unsafe fn add_legacy_eh(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::legacy_eh,
        );
    }

    #[inline]
    pub unsafe fn add_memory64(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::memory64,
        );
    }

    #[inline]
    pub unsafe fn add_multi_memory(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::multi_memory,
        );
    }

    #[inline]
    pub unsafe fn add_multi_value(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::multi_value,
        );
    }

    #[inline]
    pub unsafe fn add_mutable_globals(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::mutable_globals,
        );
    }

    #[inline]
    pub unsafe fn add_non_trapping_float_to_int(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::non_trapping_float_to_int,
        );
    }

    #[inline]
    pub unsafe fn add_reftypes(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::reftypes,
        );
    }

    #[inline]
    pub unsafe fn add_relaxed_simd(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::relaxed_simd,
        );
    }

    #[inline]
    pub unsafe fn add_return_call(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::return_call,
        );
    }

    #[inline]
    pub unsafe fn add_shared(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::shared,
        );
    }

    #[inline]
    pub unsafe fn add_shared_memory(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::shared_memory,
        );
    }

    #[inline]
    pub unsafe fn add_sign_extension_ops(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::sign_extension_ops,
        );
    }

    #[inline]
    pub unsafe fn add_simd(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::simd,
        );
    }

    #[inline]
    pub unsafe fn add_stringref(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::stringref,
        );
    }

    #[inline]
    pub unsafe fn add_threads(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::threads,
        );
    }

    #[inline]
    pub unsafe fn add_typed_funcref(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::typed_funcref,
        );
    }

    #[inline]
    pub unsafe fn add_wasmfx(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::wasmfx,
        );
    }

    #[inline]
    pub unsafe fn add_wide_arithmetic(this: *mut Self) {
        EnumSet_WasmDetectedFeature_usize::Add(
            this as *mut EnumSet_WasmDetectedFeature_usize,
            wasm_detected_feature::wide_arithmetic,
        );
    }

    #[inline]
    pub unsafe fn has_exnref(self) -> bool { self.base.contains(wasm_detected_feature::exnref) }

    #[inline]
    pub unsafe fn has_gc(self) -> bool { self.base.contains(wasm_detected_feature::gc) }

    #[inline]
    pub unsafe fn has_imported_strings(self) -> bool { self.base.contains(wasm_detected_feature::imported_strings) }

    #[inline]
    pub unsafe fn has_imported_strings_utf8(self) -> bool {
        self.base.contains(wasm_detected_feature::imported_strings_utf8)
    }

    #[inline]
    pub unsafe fn has_legacy_eh(self) -> bool { self.base.contains(wasm_detected_feature::legacy_eh) }

    #[inline]
    pub unsafe fn has_relaxed_simd(self) -> bool { self.base.contains(wasm_detected_feature::relaxed_simd) }

    #[inline]
    pub unsafe fn has_shared(self) -> bool { self.base.contains(wasm_detected_feature::shared) }

    #[inline]
    pub unsafe fn has_simd(self) -> bool { self.base.contains(wasm_detected_feature::simd) }

    #[inline]
    pub unsafe fn has_stringref(self) -> bool { self.base.contains(wasm_detected_feature::stringref) }

    #[inline]
    pub unsafe fn has_typed_funcref(self) -> bool { self.base.contains(wasm_detected_feature::typed_funcref) }
}

pub type CompileTimeImport = i32;
pub mod compile_time_import {
    pub const kJsString: i32 = 0;
    pub const kStringConstants: i32 = 1;
    pub const kTextEncoder: i32 = 2;
    pub const kTextDecoder: i32 = 3;
    pub const kJsPrototypes: i32 = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileTimeImports {
    pub bits_: CompileTimeImportFlags,
    pub constants_module_: string,
}

impl rt::Destroy for CompileTimeImports {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompileTimeImports) { CompileTimeImports::dtor(this) }
}

impl CompileTimeImports {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).constants_module_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).bits_ = CompileTimeImportFlags::new();
        string::ctor(&raw mut (*this).constants_module_);
    }

    #[inline]
    pub unsafe fn wasm_ctor_CompileTimeImports_ref_a7bfb(this: *mut Self, other: *const Self) {
        (*this).bits_ = (*other).bits_;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).constants_module_, &raw const (*other).constants_module_);
    }

    #[inline]
    pub unsafe fn wasm_ctor_CompileTimeImports_ref_30145(this: *mut Self, other: *mut Self) {
        (*this).bits_ = CompileTimeImportFlags::new();
        string::ctor(&raw mut (*this).constants_module_);
        Self::op_assign(this, other);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).bits_ = (*other).bits_;
        string::__Cr_op_assign_string_ref_7549b(
            &raw mut (*this).constants_module_,
            &raw mut (*other).constants_module_,
        );
        this
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).bits_.empty() }

    #[inline]
    pub unsafe fn has_string_constants(this: *const Self, name: span_const_u8) -> bool {
        (*this).bits_.contains(compile_time_import::kStringConstants)
            && string::size(&raw const (*this).constants_module_) == name.size()
            && equal_ec43(name.begin(), name.end(), string::begin_const(&raw const (*this).constants_module_))
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, imp: CompileTimeImport) -> bool { (*this).bits_.contains(imp) }

    #[inline]
    pub unsafe fn op_cmp(this: *const Self, other: *const Self) -> strong_ordering {
        let cmp: strong_ordering = (*this).bits_.op_cmp((*other).bits_);
        if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696(cmp, _CmpUnspecifiedParam { _empty: 0 }) {
            return cmp;
        }
        let cmp = op_cmp_i8_char_traits_i8_allocator_i8_string_ref(
            &raw const (*this).constants_module_,
            &raw const (*other).constants_module_,
        );
        if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696(cmp, _CmpUnspecifiedParam { _empty: 0 }) {
            return cmp;
        }
        strong_ordering::equal
    }

    #[inline]
    pub unsafe fn Add(this: *mut Self, imp: CompileTimeImport) {
        CompileTimeImportFlags::Add(&raw mut (*this).bits_, imp);
    }

    #[inline]
    pub unsafe fn constants_module(this: *mut Self) -> *mut string { &raw mut (*this).constants_module_ }

    #[inline]
    pub unsafe fn constants_module_const(this: *const Self) -> *const string { &raw const (*this).constants_module_ }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> CompileTimeImportFlags { (*this).bits_ }
}
