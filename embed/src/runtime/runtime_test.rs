// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-test.cc
// What libv8.so has in another form than src/runtime/runtime_test.rs, or alone.

use super::*;

pub unsafe extern "C" fn return_null_c(p0: *const FunctionCallbackInfo<Value>) { return_null(Ptr::new(p0)) }

#[inline(always)]
pub unsafe fn runtime_get_undetectable_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
    let desc = ObjectTemplate::make(v8_isolate, Local::new());
    desc.mark_as_undetectable();
    desc.set_call_as_function_handler(Some(return_null_c), Local::new());
    let obj = Ptr::to(&mut desc.new_instance(v8_isolate.get_current_context())).to_local_checked();
    TaggedObject::from_tagged_impl(Utils::open_direct_handle_object(obj.deref()).deref().base.base)
}

pub unsafe extern "C" fn call_as_function_c(p0: *const FunctionCallbackInfo<Value>) { call_as_function(Ptr::new(p0)) }

#[inline(always)]
pub unsafe fn runtime_get_callable_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    let target_function_name = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
    let t = FunctionTemplate::make(
        v8_isolate,
        None,
        Local::new(),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        Ptr::null(),
        0,
        0,
        0,
    );
    let instance_template = t.instance_template();
    instance_template.set_call_as_function_handler(
        Some(call_as_function_c),
        Local::from_local(Utils::to_local_string(target_function_name)),
    );
    v8_isolate.get_current_context();
    let instance = Ptr::to(
        &mut Ptr::to(&mut t.get_function(v8_isolate.get_current_context()))
            .to_local_checked()
            .new_instance(v8_isolate.get_current_context()),
    )
    .to_local_checked();
    TaggedObject::from_tagged_impl(Utils::open_direct_handle_object(instance.deref()).deref().base.base)
}

#[inline(always)]
pub unsafe fn runtime_schedule_gc_in_stack_check_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    isolate.request_interrupt(RuntimeScheduleGCInStackCheckImplClosure { _empty: 0 }.to_fn(), Ptr::null());
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeScheduleGCInStackCheckImplClosure {
    pub _empty: u8,
}

impl RuntimeScheduleGCInStackCheckImplClosure {
    #[inline]
    pub unsafe fn __invoke(isolate: Ptr<v8_isolate::Isolate>, p2: Ptr<rt::c_void>) {
        rt::zeroed!(Self).call(isolate, p2);
    }

    pub unsafe extern "C" fn __invoke_c(p0: *mut v8_isolate::Isolate, p1: *mut rt::c_void) {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)> {
        Some(Self::__invoke_c)
    }

    #[inline]
    pub unsafe fn call(&self, isolate: Ptr<v8_isolate::Isolate>, p2: Ptr<rt::c_void>) {
        isolate.request_garbage_collection_for_testing(GarbageCollectionType::FullGarbageCollection);
    }
}

pub unsafe extern "C" fn disallow_codegen_from_strings_callback_c(p0: u64, p1: u64, p2: bool) -> rt::Words<u64, u64> {
    rt::same_bytes(disallow_codegen_from_strings_callback(rt::same_bytes(p0), rt::same_bytes(p1), p2))
}

#[inline(always)]
pub unsafe fn runtime_disallow_codegen_from_strings_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    check_unless_fuzzing!(args.length() == 1, c"args.length() == 1");
    check_unless_fuzzing!(is_boolean(args.index(0)), c"IsBoolean(args[0])");
    let flag = cast::<Boolean, Object, _, Tagged<Boolean>>(args.index(0)).to_bool(isolate);
    let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
    v8_isolate.set_modify_code_generation_from_strings_callback(if flag {
        Some(disallow_codegen_from_strings_callback_c)
    } else {
        None
    });
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}
