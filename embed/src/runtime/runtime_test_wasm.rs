// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-test-wasm.cc
// What libv8.so has in another form than src/runtime/runtime_test_wasm.rs, or alone.

use super::*;

pub unsafe extern "C" fn wasm_module_override_c(p0: *mut v8_isolate::Isolate, p1: usize) -> bool {
    wasm_module_override(p0, rt::same_bytes(p1))
}

pub unsafe extern "C" fn wasm_instance_override_c(p0: *mut v8_isolate::Isolate, p1: usize) -> bool {
    wasm_instance_override(p0, rt::same_bytes(p1))
}

#[inline(always)]
pub unsafe fn runtime_set_wasm_compile_controls_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if args.length() != 2 || !is_smi_object(args.index(0)) || !is_boolean(args.index(1)) {
        return crash_unless_fuzzing(isolate);
    }
    let v8_isolate = isolate as *mut v8_isolate::Isolate;
    let block_size = args.smi_value_at(0);
    let allow_async =
        Boolean::to_bool(cast::<TaggedObject, Tagged<Boolean>, Boolean, Object>(args.index(1)).arrow(), isolate);
    let _guard = rt::scoped(MutexGuard::new(LazyMutex::pointer::<8>(G_PER_ISOLATE_WASM_CONTROLS_MUTEX.p())));
    let ctrl = WasmCompileControlsMap::index_copy_2(get_per_isolate_wasm_controls(), &raw const v8_isolate);
    (*ctrl).allow_any_size_for_async = allow_async;
    (*ctrl).max_wasm_buffer_size = block_size as u32;
    v8_isolate::Isolate::set_wasm_module_callback(v8_isolate, Some(wasm_module_override_c));
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

#[inline(always)]
pub unsafe fn runtime_set_wasm_instantiate_controls_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let v8_isolate = isolate as *mut v8_isolate::Isolate;
    v8_isolate::Isolate::set_wasm_instance_callback(v8_isolate, Some(wasm_instance_override_c));
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe extern "C" fn disallow_wasm_codegen_from_strings_callback_c(p0: usize, p1: usize) -> bool {
    disallow_wasm_codegen_from_strings_callback(rt::same_bytes(p0), rt::same_bytes(p1))
}

#[inline(always)]
pub unsafe fn runtime_disallow_wasm_codegen_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if args.length() != 1 || !is_boolean(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let flag = Boolean::to_bool(cast::<TaggedObject, Tagged<Boolean>, Boolean, Object>(args.index(0)).arrow(), isolate);
    let v8_isolate = isolate as *mut v8_isolate::Isolate;
    v8_isolate::Isolate::set_allow_wasm_code_generation_callback(
        v8_isolate,
        if flag { Some(disallow_wasm_codegen_from_strings_callback_c) } else { None },
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}
