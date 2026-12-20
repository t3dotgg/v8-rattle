// Copyright 2007, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googlemock/include/gmock/gmock-actions.h

use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::Object;
use crate::lib::functional::{__policy_storage, function, function_2, function_3, function_4, function_6};
use crate::lib::optional::optional;
use crate::lib::tuple::{tuple_0, tuple_1_4};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::node::Node;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::test_::unittests::copies::lib::tuple::{TupleEmbedderStackState, TupleFnFunctionRef, TupleGCConfig};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{apply_embedder_stack_state,
apply_gc_config, apply_tuple};
use crate::test_::unittests::libplatform::default_platform_unittest::DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    Action, BuiltInDefaultValue, BuiltInDefaultValueBool, BuiltInDefaultValueGetter, BuiltInDefaultValueUsize,
    DefaultValue, ImplState, OnceAction, OnceActionIgnoreIncomingArguments, OnceActionIgnoreIncomingArgumentsU32,
    OnceAction_2, OnceImpl, ReturnAction, ReturnActionImpl, StdFunctionAdaptor, ValueProducer, ValueProducerVtable,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils;
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{
    apply, apply_tuple_4,
};
use crate::third_party::googletest::src::googlemock::src::gmock_internal_utils::illegal_do_default;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::implicit_cast_;

impl BuiltInDefaultValueGetter<optional<EmbedderStackState>> {
    #[inline]
    pub unsafe fn get() -> optional<EmbedderStackState> { optional::<EmbedderStackState>::new_embedder_stack_state() }
}

impl BuiltInDefaultValueGetter<optional<i32>> {
    #[inline]
    pub unsafe fn get() -> optional<i32> { optional::<i32>::new_2() }
}

impl BuiltInDefaultValueGetter<Maybe<bool>> {
    #[inline]
    pub unsafe fn get() -> Maybe<bool> { Maybe::<bool>::new() }
}

impl BuiltInDefaultValueGetter<Maybe<u32>> {
    #[inline]
    pub unsafe fn get() -> Maybe<u32> { Maybe::<u32>::new() }
}

impl BuiltInDefaultValueGetter<Reduction> {
    #[inline]
    pub unsafe fn get() -> Reduction { Reduction::new(std::ptr::null_mut::<Node>()) }
}

impl BuiltInDefaultValue<Maybe<bool>> {
    #[inline]
    pub unsafe fn get_bool() -> Maybe<bool> { BuiltInDefaultValueGetter::<Maybe<bool>>::get() }
}

impl BuiltInDefaultValue<Maybe<u32>> {
    #[inline]
    pub unsafe fn get_u32() -> Maybe<u32> { BuiltInDefaultValueGetter::<Maybe<u32>>::get() }
}

impl BuiltInDefaultValue<Reduction> {
    #[inline]
    pub unsafe fn get_reduction() -> Reduction { BuiltInDefaultValueGetter::<Reduction>::get() }
}

/// This partial specialization defines the default values for pointer
/// types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltInDefaultValuePtr {
    pub _empty: u8,
}

impl BuiltInDefaultValuePtr {
    #[inline]
    pub unsafe fn exists() -> bool { true }

    #[inline]
    pub unsafe fn get() -> *const i8 { std::ptr::null::<i8>() }
}

impl StdFunctionAdaptor<OnceImpl<i32, usize>> {
    /// Rather than explicitly returning Result, we return whatever the wrapped
    /// callable returns. This allows for compatibility with existing uses like
    /// the following, when the mocked function returns void:
    ///
    ///     EXPECT_CALL(mock_fn, Call)
    ///         .will_once([&] {
    ///            [...]
    ///            return 0;
    ///         });
    ///
    /// Such a callable can be turned into std::function<void()>. If we use an
    /// explicit return type of Result here then it *doesn't* work with
    /// std::function, because we'll get a "void function should not return a
    /// value" error.
    ///
    /// We need not worry about incompatible result types because the SFINAE on
    /// OnceAction already checks this for us. std::is_invocable_r_v itself makes
    /// the same allowance for void result types.
    #[inline]
    pub unsafe fn call_fn(self) -> usize { OnceImpl::<i32, usize>::call_usize(self.callable.deref()) }
}

impl StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32> {
    #[inline]
    pub unsafe fn call_shared_array_buffer(
        self,
        args: *mut *mut Isolate,
        args_2: *mut Local<SharedArrayBuffer>,
    ) -> Maybe<u32> {
        OnceActionIgnoreIncomingArgumentsU32::call(self.callable.deref(), args, args_2)
    }
}

impl StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>> {
    #[inline]
    pub unsafe fn call_reduction(self, args: *mut *mut Node) -> Reduction {
        OnceActionIgnoreIncomingArguments::<OnceImpl<Reduction, Reduction>>::call(self.callable.deref(), args)
    }
}

impl StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure> {
    #[inline]
    pub unsafe fn call_fn(self) {
        DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure::call(self.callable.deref());
    }
}

impl OnceActionIgnoreIncomingArgumentsU32 {
    #[inline]
    pub unsafe fn call(this: *mut Self, p1: *mut *mut Isolate, p2: *mut Local<SharedArrayBuffer>) -> Maybe<u32> {
        OnceImpl::<Maybe<u32>, Maybe<u32>>::call(&raw mut (*this).callable)
    }
}

impl OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>> {
    #[inline]
    pub unsafe fn call(this: *mut Self, p1: *mut *mut Node) -> Reduction {
        OnceImpl::<Reduction, Reduction>::call(&raw mut (*this).callable)
    }
}

impl OnceAction<function_2<usize>> {
    /// Invoke the underlying action callable with which we were constructed,
    /// handing it the supplied arguments.
    #[inline]
    pub unsafe fn call(this: *mut Self) -> usize { function_2::<usize>::call(&raw const (*this).function) }
}

impl OnceAction_2 {
    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut Isolate, args_2: u32) -> MaybeLocal<SharedArrayBuffer> {
        function_4::<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>::call_2(
            &raw const (*this).function,
            args,
            args_2,
        )
    }
}

impl OnceAction<function_6> {
    #[inline]
    pub unsafe fn call(this: *mut Self) { function_6::call(&raw const (*this).function); }
}

impl ValueProducer<Reduction> {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ValueProducerVtable<Reduction>)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(VALUE_PRODUCER_VTABLE), _of: std::marker::PhantomData } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedValueProducer {
    pub base: ValueProducer<Reduction>,
    pub value: Reduction,
}

impl FixedValueProducer {
    #[inline]
    pub unsafe fn new(value: Reduction) -> Self {
        let mut this = Self { base: ValueProducer::<Reduction>::new(), value };
        this.base.vptr = rt::table!(FIXED_VALUE_PRODUCER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn produce(this: *mut Self) -> Reduction { (*this).value }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ValueProducer::<Reduction>::destroy(this as *mut ValueProducer<Reduction>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedValueProducerVtable {
    pub destroy: unsafe fn(*mut FixedValueProducer),
    pub delete: unsafe fn(*mut FixedValueProducer),
    pub produce: unsafe fn(*mut FixedValueProducer) -> Reduction,
}

impl DefaultValue<Reduction> {
    /// Sets the default value for type T; requires T to be
    /// copy-constructable and have a public destructor.
    #[inline]
    pub unsafe fn set(x: Reduction) {
        let p = *DEFAULT_VALUE_PRODUCER_REDUCTION.p();
        if !p.is_null() {
            ValueProducer::<Reduction>::delete(p);
        }
        *DEFAULT_VALUE_PRODUCER_REDUCTION.p() = rt::new_at(
            rt::operator_new(size_of::<FixedValueProducer>()) as *mut FixedValueProducer,
            FixedValueProducer::new(x),
        ) as *mut ValueProducer<Reduction>;
    }

    /// Unsets the default value for type T.
    #[inline]
    pub unsafe fn clear() {
        let p = *DEFAULT_VALUE_PRODUCER_REDUCTION.p();
        if !p.is_null() {
            ValueProducer::<Reduction>::delete(p);
        }
        *DEFAULT_VALUE_PRODUCER_REDUCTION.p() = std::ptr::null_mut::<ValueProducer<Reduction>>();
    }

    /// Returns true if and only if the user has set the default value for type T.
    #[inline]
    pub unsafe fn is_set() -> bool { !(*DEFAULT_VALUE_PRODUCER_REDUCTION.p()).is_null() }

    /// Returns the default value for type T if the user has set one;
    /// otherwise returns the built-in default value. Requires that Exists()
    /// is true, which ensures that the return value is well-defined.
    #[inline]
    pub unsafe fn get() -> Reduction {
        if (*DEFAULT_VALUE_PRODUCER_REDUCTION.p()).is_null() {
            BuiltInDefaultValue::<Reduction>::get_reduction()
        } else {
            FixedValueProducer::produce(*DEFAULT_VALUE_PRODUCER_REDUCTION.p() as *mut FixedValueProducer)
        }
    }
}

impl DefaultValue<bool> {
    #[inline]
    pub unsafe fn is_set() -> bool { !(*DEFAULT_VALUE_PRODUCER_BOOL.p()).is_null() }

    #[inline]
    pub unsafe fn get() -> bool {
        if (*DEFAULT_VALUE_PRODUCER_BOOL.p()).is_null() {
            BuiltInDefaultValueBool::get()
        } else {
            ValueProducer::<bool>::produce(*DEFAULT_VALUE_PRODUCER_BOOL.p())
        }
    }
}

impl DefaultValue<*const i8> {
    #[inline]
    pub unsafe fn is_set() -> bool { !(*DEFAULT_VALUE_PRODUCER_STR.p()).is_null() }

    #[inline]
    pub unsafe fn get() -> *const i8 {
        if (*DEFAULT_VALUE_PRODUCER_STR.p()).is_null() {
            BuiltInDefaultValuePtr::get()
        } else {
            ValueProducer::<*const i8>::produce(*DEFAULT_VALUE_PRODUCER_STR.p())
        }
    }
}

impl DefaultValue<optional<EmbedderStackState>> {
    #[inline]
    pub unsafe fn is_set() -> bool { !(*DEFAULT_VALUE_PRODUCER_EMBEDDER_STACK_STATE.p()).is_null() }

    #[inline]
    pub unsafe fn get() -> optional<EmbedderStackState> {
        if (*DEFAULT_VALUE_PRODUCER_EMBEDDER_STACK_STATE.p()).is_null() {
            BuiltInDefaultValue::<optional<EmbedderStackState>>::get()
        } else {
            ValueProducer::<optional<EmbedderStackState>>::produce(*DEFAULT_VALUE_PRODUCER_EMBEDDER_STACK_STATE.p())
        }
    }
}

impl DefaultValue<optional<i32>> {
    #[inline]
    pub unsafe fn is_set() -> bool { !(*DEFAULT_VALUE_PRODUCER_I32.p()).is_null() }

    #[inline]
    pub unsafe fn get() -> optional<i32> {
        if (*DEFAULT_VALUE_PRODUCER_I32.p()).is_null() {
            BuiltInDefaultValue::<optional<i32>>::get()
        } else {
            ValueProducer::<optional<i32>>::produce(*DEFAULT_VALUE_PRODUCER_I32.p())
        }
    }
}

impl DefaultValue<usize> {
    #[inline]
    pub unsafe fn is_set() -> bool { !(*DEFAULT_VALUE_PRODUCER_USIZE.p()).is_null() }

    #[inline]
    pub unsafe fn get() -> usize {
        if (*DEFAULT_VALUE_PRODUCER_USIZE.p()).is_null() {
            BuiltInDefaultValueUsize::get()
        } else {
            ValueProducer::<usize>::produce(*DEFAULT_VALUE_PRODUCER_USIZE.p())
        }
    }
}

impl DefaultValue<Maybe<bool>> {
    #[inline]
    pub unsafe fn is_set() -> bool { !(*DEFAULT_VALUE_PRODUCER_BOOL_MAYBE.p()).is_null() }

    #[inline]
    pub unsafe fn get() -> Maybe<bool> {
        if (*DEFAULT_VALUE_PRODUCER_BOOL_MAYBE.p()).is_null() {
            BuiltInDefaultValue::<Maybe<bool>>::get_bool()
        } else {
            ValueProducer::<Maybe<bool>>::produce(*DEFAULT_VALUE_PRODUCER_BOOL_MAYBE.p())
        }
    }
}

impl DefaultValue<Maybe<u32>> {
    #[inline]
    pub unsafe fn is_set() -> bool { !(*DEFAULT_VALUE_PRODUCER_U32.p()).is_null() }

    #[inline]
    pub unsafe fn get() -> Maybe<u32> {
        if (*DEFAULT_VALUE_PRODUCER_U32.p()).is_null() {
            BuiltInDefaultValue::<Maybe<u32>>::get_u32()
        } else {
            ValueProducer::<Maybe<u32>>::produce(*DEFAULT_VALUE_PRODUCER_U32.p())
        }
    }
}

impl DefaultValue<MaybeLocal<Object>> {
    #[inline]
    pub unsafe fn is_set() -> bool { !(*DEFAULT_VALUE_PRODUCER_OBJECT.p()).is_null() }

    #[inline]
    pub unsafe fn get() -> MaybeLocal<Object> {
        if (*DEFAULT_VALUE_PRODUCER_OBJECT.p()).is_null() {
            BuiltInDefaultValue::<MaybeLocal<Object>>::get()
        } else {
            ValueProducer::<MaybeLocal<Object>>::produce(*DEFAULT_VALUE_PRODUCER_OBJECT.p())
        }
    }
}

impl DefaultValue<MaybeLocal<SharedArrayBuffer>> {
    #[inline]
    pub unsafe fn is_set() -> bool { !(*DEFAULT_VALUE_PRODUCER_SHARED_ARRAY_BUFFER.p()).is_null() }

    #[inline]
    pub unsafe fn get() -> MaybeLocal<SharedArrayBuffer> {
        if (*DEFAULT_VALUE_PRODUCER_SHARED_ARRAY_BUFFER.p()).is_null() {
            BuiltInDefaultValue::<MaybeLocal<SharedArrayBuffer>>::get()
        } else {
            ValueProducer::<MaybeLocal<SharedArrayBuffer>>::produce(*DEFAULT_VALUE_PRODUCER_SHARED_ARRAY_BUFFER.p())
        }
    }
}

pub static VALUE_PRODUCER_VTABLE: rt::Const<(rt::VTable<ValueProducerVtable<Reduction>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ValueProducerVtable::<Reduction> {
            destroy: ValueProducer::<Reduction>::destroy,
            delete: |p0| unsafe {
                ValueProducer::<Reduction>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            produce: |p0| rt::pure_virtual(),
        },
    },));

pub static FIXED_VALUE_PRODUCER_VTABLE: rt::Const<(rt::VTable<FixedValueProducerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixedValueProducerVtable {
            destroy: FixedValueProducer::destroy,
            delete: |p0| unsafe {
                FixedValueProducer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            produce: FixedValueProducer::produce,
        },
    },));

pub static DEFAULT_VALUE_PRODUCER_BOOL: rt::Global<*mut ValueProducer<bool>> =
    rt::Global::new(std::ptr::null_mut::<ValueProducer<bool>>());

pub static DEFAULT_VALUE_PRODUCER_STR: rt::Global<*mut ValueProducer<*const i8>> =
    rt::Global::new(std::ptr::null_mut::<ValueProducer<*const i8>>());

pub static DEFAULT_VALUE_PRODUCER_EMBEDDER_STACK_STATE: rt::Global<*mut ValueProducer<optional<EmbedderStackState>>> =
    rt::Global::new(std::ptr::null_mut::<ValueProducer<optional<EmbedderStackState>>>());

pub static DEFAULT_VALUE_PRODUCER_I32: rt::Global<*mut ValueProducer<optional<i32>>> =
    rt::Global::new(std::ptr::null_mut::<ValueProducer<optional<i32>>>());

pub static DEFAULT_VALUE_PRODUCER_USIZE: rt::Global<*mut ValueProducer<usize>> =
    rt::Global::new(std::ptr::null_mut::<ValueProducer<usize>>());

pub static DEFAULT_VALUE_PRODUCER_BOOL_MAYBE: rt::Global<*mut ValueProducer<Maybe<bool>>> =
    rt::Global::new(std::ptr::null_mut::<ValueProducer<Maybe<bool>>>());

pub static DEFAULT_VALUE_PRODUCER_U32: rt::Global<*mut ValueProducer<Maybe<u32>>> =
    rt::Global::new(std::ptr::null_mut::<ValueProducer<Maybe<u32>>>());

pub static DEFAULT_VALUE_PRODUCER_OBJECT: rt::Global<*mut ValueProducer<MaybeLocal<Object>>> =
    rt::Global::new(std::ptr::null_mut::<ValueProducer<MaybeLocal<Object>>>());

pub static DEFAULT_VALUE_PRODUCER_SHARED_ARRAY_BUFFER: rt::Global<*mut ValueProducer<MaybeLocal<SharedArrayBuffer>>> =
    rt::Global::new(std::ptr::null_mut::<ValueProducer<MaybeLocal<SharedArrayBuffer>>>());

pub static DEFAULT_VALUE_PRODUCER_REDUCTION: rt::Global<*mut ValueProducer<Reduction>> =
    rt::Global::new(std::ptr::null_mut::<ValueProducer<Reduction>>());

impl Action<function_3<*mut FunctionRef<unsafe fn(usize) -> bool>>> {
    /// Performs the action.  Note that this method is const even though
    /// the corresponding method in ActionInterface is not.  The reason
    /// is that a const Action<F> means that it cannot be re-bound to
    /// another concrete action, not that the concrete action it binds to
    /// cannot change state.  (Think of the difference between a const
    /// pointer and a pointer to const.)
    #[inline]
    pub unsafe fn perform_fn(this: *const Self, mut args: TupleFnFunctionRef) -> bool {
        if Self::is_do_default(this) {
            illegal_do_default(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        apply::<FunctionRef<unsafe fn(usize) -> bool>, bool, TupleFnFunctionRef>(&raw const (*this).fun, &raw mut args)
    }
}

impl Action<function_2<*const i8>> {
    #[inline]
    pub unsafe fn perform_tuple_2(this: *const Self, args: tuple_0) -> *const i8 {
        if Self::is_do_default(this) {
            illegal_do_default(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        apply_tuple_4::<*const i8>(&raw const (*this).fun, args)
    }
}

impl Action<function_6> {
    #[inline]
    pub unsafe fn perform_tuple(this: *const Self, args: tuple_0) {
        if Self::is_do_default(this) {
            illegal_do_default(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        apply_tuple(&raw const (*this).fun, args);
    }
}

impl Action<function<*const __policy_storage, i32>> {
    #[inline]
    pub unsafe fn perform_embedder_stack_state(this: *const Self, mut args: TupleEmbedderStackState) {
        if Self::is_do_default(this) {
            illegal_do_default(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        apply_embedder_stack_state(&raw const (*this).fun, &raw mut args);
    }
}

impl Action<function<*const __policy_storage, *mut GCConfig>> {
    #[inline]
    pub unsafe fn perform_gc_config(this: *const Self, mut args: TupleGCConfig) {
        if Self::is_do_default(this) {
            illegal_do_default(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        apply_gc_config(&raw const (*this).fun, &raw mut args);
    }
}

impl Action<function<*const __policy_storage, usize>> {
    #[inline]
    pub unsafe fn perform_usize(this: *const Self, mut args: tuple_1_4) {
        if Self::is_do_default(this) {
            illegal_do_default(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        gmock_internal_utils::apply_tuple::<usize, tuple_1_4>(&raw const (*this).fun, &raw mut args);
    }
}

impl ImplState<i32, usize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, input_value_in: i32) {
        (*this).input_value = input_value_in;
        (*this).value = (*this).input_value as usize;
    }
}

impl ImplState<Local<SharedArrayBuffer>, MaybeLocal<SharedArrayBuffer>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, input_value_in: Local<SharedArrayBuffer>) {
        (*this).input_value = input_value_in;
        (*this).value = implicit_cast_::<MaybeLocal<SharedArrayBuffer>>(MaybeLocal::<SharedArrayBuffer>::from_local(
            (*this).input_value,
        ));
    }
}

impl ImplState<Maybe<u32>, Maybe<u32>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, input_value_in: Maybe<u32>) {
        (*this).input_value = input_value_in;
        (*this).value = implicit_cast_::<Maybe<u32>>((*this).input_value);
    }
}

impl OnceImpl<i32, usize> {
    #[inline]
    pub unsafe fn call_usize(this: *mut Self) -> usize { *(*this).input_value.deref() as usize }
}

impl ReturnAction<i32> {
    #[inline]
    pub unsafe fn to_fn_once_action_usize(ret: *mut OnceAction<function_2<usize>>, this: *mut Self) {
        // NOLINT
        OnceAction::<function_2<usize>>::construct::<OnceImpl<i32, usize>, OnceImpl<i32, usize>>(
            ret,
            rt::scoped(OnceImpl::<i32, usize>::new((*this).value)).0,
        );
    }

    #[inline]
    pub unsafe fn to_fn_action_usize(ret: *mut Action<function_2<usize>>, this: *const Self) {
        // NOLINT
        Action::<function_2<usize>>::construct::<ReturnActionImpl<i32, usize>, ReturnActionImpl<i32, usize>>(
            ret,
            rt::scoped(ReturnActionImpl::<i32, usize>::new((*this).value)).0,
        );
    }
}
