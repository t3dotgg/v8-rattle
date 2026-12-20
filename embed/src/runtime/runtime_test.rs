// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-test.cc
// What libv8.so has in another form than src/runtime/runtime_test.rs, or alone.

use super::*;

pub unsafe extern "C" fn return_null_c(p0: *const FunctionCallbackInfo<Value>) { return_null(p0) }

#[inline(always)]
pub unsafe fn runtime_get_undetectable_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let v8_isolate = isolate as *mut v8_isolate::Isolate;
    let desc = ObjectTemplate::make(v8_isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::mark_as_undetectable(Local::<ObjectTemplate>::arrow(&raw const desc));
    ObjectTemplate::set_call_as_function_handler(
        Local::<ObjectTemplate>::arrow(&raw const desc),
        Some(return_null_c),
        Local::<Data>::new(),
    );
    let obj = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const desc),
        v8_isolate::Isolate::get_current_context(v8_isolate),
    ));
    TaggedObject::from_tagged_impl(
        Utils::open_direct_handle_object(Local::<v8_object::Object>::deref(&raw const obj)).deref().base.base,
    )
}

pub unsafe extern "C" fn call_as_function_c(p0: *const FunctionCallbackInfo<Value>) { call_as_function(p0) }

#[inline(always)]
pub unsafe fn runtime_get_callable_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let target_function_name = DirectHandle::<String>::from_handle(args.at::<String>(0));
    let v8_isolate = isolate as *mut v8_isolate::Isolate;
    let t = FunctionTemplate::make(
        v8_isolate,
        None,
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    let instance_template = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const t));
    ObjectTemplate::set_call_as_function_handler(
        Local::<ObjectTemplate>::arrow(&raw const instance_template),
        Some(call_as_function_c),
        Local::<Data>::from_local(Utils::to_local_string(target_function_name)),
    );
    v8_isolate::Isolate::get_current_context(v8_isolate);
    let instance = MaybeLocal::<v8_object::Object>::to_local_checked(&mut Function::new_instance(
        Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const t),
            v8_isolate::Isolate::get_current_context(v8_isolate),
        ))),
        v8_isolate::Isolate::get_current_context(v8_isolate),
    ));
    TaggedObject::from_tagged_impl(
        Utils::open_direct_handle_object(Local::<v8_object::Object>::deref(&raw const instance)).deref().base.base,
    )
}

#[inline(always)]
pub unsafe fn runtime_schedule_gc_in_stack_check_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    Isolate::request_interrupt(
        isolate,
        RuntimeScheduleGCInStackCheckImplClosure::to_fn(&RuntimeScheduleGCInStackCheckImplClosure { _empty: 0 }),
        std::ptr::null_mut::<rt::c_void>(),
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeScheduleGCInStackCheckImplClosure {
    pub _empty: u8,
}

impl RuntimeScheduleGCInStackCheckImplClosure {
    #[inline]
    pub unsafe fn __invoke(isolate: *mut v8_isolate::Isolate, p2: *mut rt::c_void) {
        Self::call(std::ptr::null::<Self>(), isolate, p2);
    }

    pub unsafe extern "C" fn __invoke_c(p0: *mut v8_isolate::Isolate, p1: *mut rt::c_void) { Self::__invoke(p0, p1) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)> {
        Some(Self::__invoke_c)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut v8_isolate::Isolate, p2: *mut rt::c_void) {
        v8_isolate::Isolate::request_garbage_collection_for_testing(
            isolate,
            GarbageCollectionType::FullGarbageCollection,
        );
    }
}

pub unsafe extern "C" fn disallow_codegen_from_strings_callback_c(
    p0: usize,
    p1: usize,
    p2: bool,
) -> ModifyCodeGenerationFromStringsResult {
    disallow_codegen_from_strings_callback(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

#[inline(always)]
pub unsafe fn runtime_disallow_codegen_from_strings_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_boolean(args.index(0)), c"IsBoolean(args[0])");
    let flag = Boolean::to_bool(cast::<TaggedObject, Tagged<Boolean>, Boolean, Object>(args.index(0)).arrow(), isolate);
    let v8_isolate = isolate as *mut v8_isolate::Isolate;
    v8_isolate::Isolate::set_modify_code_generation_from_strings_callback(
        v8_isolate,
        if flag { Some(disallow_codegen_from_strings_callback_c) } else { None },
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}
