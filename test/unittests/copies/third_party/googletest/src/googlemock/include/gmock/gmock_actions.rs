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

use std::marker::PhantomData;
use std::ptr;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::Object;
use crate::lib::functional::{
    __policy_storage, function, function_17, function_18, function_2, function_29, function_3, function_30,
    function_31, function_5, function_6, function_7,
};
use crate::lib::optional::optional_2;
use crate::lib::tuple::tuple_0;
use crate::lib::type_traits::false_type;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::node::Node;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::test_::unittests::copies::lib::functional::eq_node;
use crate::test_::unittests::copies::lib::tuple::TupleFnFunctionRef;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::apply_tuple_2;
use crate::test_::unittests::libplatform::default_platform_unittest::DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure;
use crate::test_::unittests::objects::value_serializer_unittest::{
    ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
    ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3,
    ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3,
    ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2,
    ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    Action, Action_2, Action_3, BuiltInDefaultValue, BuiltInDefaultValueBool, BuiltInDefaultValueGetter,
    BuiltInDefaultValueUsize, CallableTag, DefaultValue, ImplState, OnceAction, OnceActionIgnoreIncomingArguments,
    OnceActionIgnoreIncomingArgumentsU32, OnceAction_2, OnceImpl, StdFunctionAdaptor, ValueProducer,
    ValueProducerVtable,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ActionAdaptor;
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::apply_tuple;
use crate::third_party::googletest::src::googlemock::src::gmock_internal_utils::illegal_do_default;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::implicit_cast_;
use rt::{Place as _, Ptr, Text as _};

impl BuiltInDefaultValueGetter<Reduction> {
    #[inline]
    pub unsafe fn get_reduction() -> Reduction { Reduction::new(Ptr::null()) }
}

impl BuiltInDefaultValue<Reduction> {
    #[inline]
    pub unsafe fn get_reduction() -> Reduction { BuiltInDefaultValueGetter::<Reduction>::get_reduction() }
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
    pub unsafe fn get() -> Ptr<i8> { Ptr::null() }
}

impl OnceAction<function_3<usize>> {
    #[inline]
    pub unsafe fn destroy(&self) { self.function.destroy(); }

    /// Construct from a callable that is directly compatible with our mocked
    /// signature: it accepts our function type's arguments and returns something
    /// convertible to our result type.
    #[inline]
    pub unsafe fn construct(&self, callable: OnceImpl<i32, usize>) {
        self.function.construct_3(StdFunctionAdaptor::new(
            CallableTag::<OnceImpl<i32, usize>> { _empty: 0, _of: PhantomData },
            callable,
        ));
    }

    /// Invoke the underlying action callable with which we were constructed,
    /// handing it the supplied arguments.
    #[inline]
    pub unsafe fn call(&self) -> usize { self.function.call() }
}

impl OnceAction<function_6> {
    #[inline]
    pub unsafe fn destroy(&self) { self.function.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, callable: Ptr<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>) {
        self.function.construct_2(StdFunctionAdaptor::new(
            CallableTag::<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure> { _empty: 0, _of: PhantomData },
            callable,
        ));
    }

    #[inline]
    pub unsafe fn call(&self) { self.function.call(); }
}

impl
    StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure>
{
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
    pub unsafe fn call(self, args: Ptr<Isolate>) -> bool { self.callable.deref().call(args) }
}

impl StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure> {
    #[inline]
    pub unsafe fn call(self, args: Ptr<Isolate>) -> bool { self.callable.deref().call(args) }
}

impl StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure> {
    #[inline]
    pub unsafe fn call(self, args: Ptr<Isolate>) -> bool { self.callable.deref().call(args) }
}

impl StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure> {
    #[inline]
    pub unsafe fn call(self, args: Ptr<Isolate>) -> bool { self.callable.deref().call(args) }
}

impl StdFunctionAdaptor<OnceImpl<i32, usize>> {
    #[inline]
    pub unsafe fn call(self) -> usize { self.callable.deref().call_usize() }
}

impl StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure> {
    #[inline]
    pub unsafe fn call(self, args: Ptr<Isolate>, args_2: Local<Object>) -> Maybe<bool> {
        self.callable.deref().call(args, args_2)
    }
}

impl StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2> {
    #[inline]
    pub unsafe fn call(self, args: Ptr<Isolate>, args_2: Local<Object>) -> Maybe<bool> {
        self.callable.deref().call(args, args_2)
    }
}

impl StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2> {
    #[inline]
    pub unsafe fn call(self, args: Ptr<Isolate>, args_2: Local<Object>) -> Maybe<bool> {
        self.callable.deref().call(args, args_2)
    }
}

impl StdFunctionAdaptor<ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure> {
    #[inline]
    pub unsafe fn call(self, args: Ptr<Isolate>, args_2: Local<Object>) -> Maybe<bool> {
        self.callable.deref().call(args, args_2)
    }
}

impl StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32> {
    #[inline]
    pub unsafe fn call(self, args: Ptr<Ptr<Isolate>>, args_2: Ptr<Local<SharedArrayBuffer>>) -> Maybe<u32> {
        self.callable.deref().call(args, args_2)
    }
}

impl StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2> {
    #[inline]
    pub unsafe fn call(self, args: Ptr<Isolate>) -> Local<Object> { self.callable.deref().call(args) }
}

impl StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3> {
    #[inline]
    pub unsafe fn call(self, args: Ptr<Isolate>) -> Local<Object> { self.callable.deref().call(args) }
}

impl StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3> {
    #[inline]
    pub unsafe fn call(self, args: Ptr<Isolate>) -> Local<Object> { self.callable.deref().call(args) }
}

impl StdFunctionAdaptor<ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2> {
    #[inline]
    pub unsafe fn call(self, args: Ptr<Isolate>) -> Local<Object> { self.callable.deref().call(args) }
}

impl StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure> {
    #[inline]
    pub unsafe fn call(self, args: Ptr<Isolate>, args_2: u32) -> MaybeLocal<SharedArrayBuffer> { self.callable.deref().call(args, args_2) }
}

impl StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>> {
    #[inline]
    pub unsafe fn call(self, args: Ptr<Ptr<Node>>) -> Reduction { self.callable.deref().call(args) }
}

impl StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure> {
    #[inline]
    pub unsafe fn call(self) { self.callable.deref().call(); }
}

impl OnceActionIgnoreIncomingArgumentsU32 {
    #[inline]
    pub unsafe fn call(&self, p1: Ptr<Ptr<Isolate>>, p2: Ptr<Local<SharedArrayBuffer>>) -> Maybe<u32> {
        self.callable.call()
    }
}

impl OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>> {
    #[inline]
    pub unsafe fn call(&self, p1: Ptr<Ptr<Node>>) -> Reduction { self.callable.call() }
}

impl OnceAction_2 {
    #[inline]
    pub unsafe fn call(&self, args: Ptr<Isolate>, args_2: u32) -> MaybeLocal<SharedArrayBuffer> {
        self.function.call_isolate(args, args_2)
    }
}

/// An action that can only be used once.
///
/// This is accepted by will_once, which doesn't require the underlying action to
/// be copy-constructible (only move-constructible), and promises to invoke it as
/// an rvalue reference. This allows the action to work with move-only types like
/// std::move_only_function in a type-safe manner.
///
/// For example:
///
///     // Assume we have some API that needs to accept a unique pointer to some
///     // non-copyable object Foo.
///     void AcceptUniquePointer(std::unique_ptr<Foo> foo);
///
///     // We can define an action that provides a Foo to that API. Because It
///     // has to give away its unique pointer, it must not be called more than
///     // once, so its call operator is &&-qualified.
///     struct ProvideFoo {
///       std::unique_ptr<Foo> foo;
///
///       void operator()() && {
///         AcceptUniquePointer(std::move(Foo));
///       }
///     };
///
///     // This action can be used with will_once.
///     EXPECT_CALL(mock, Call)
///         .will_once(ProvideFoo{std::make_unique<Foo>(...)});
///
///     // But a call to will_repeatedly will fail to compile. This is correct,
///     // since the action cannot correctly be used repeatedly.
///     EXPECT_CALL(mock, Call)
///         .will_repeatedly(ProvideFoo{std::make_unique<Foo>(...)});
///
/// A less-contrived example would be an action that returns an arbitrary type,
/// whose &&-qualified call operator is capable of dealing with move-only types.
impl rt::Destroy for OnceAction<function_2<*mut Isolate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceAction<function_2<*mut Isolate>>) {
        OnceAction::<function_2<*mut Isolate>>::destroy(&*this)
    }
}

impl rt::Destroy for OnceAction<function_3<usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceAction<function_3<usize>>) { OnceAction::<function_3<usize>>::destroy(&*this) }
}

impl rt::Destroy for OnceAction<function_17> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceAction<function_17>) { OnceAction::<function_17>::destroy(&*this) }
}

impl rt::Destroy for OnceAction<function_18> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceAction<function_18>) { OnceAction::<function_18>::destroy(&*this) }
}

impl rt::Destroy for OnceAction<function_2<*mut Isolate, MaybeLocal<Object>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceAction<function_2<*mut Isolate, MaybeLocal<Object>>>) {
        OnceAction::<function_2<*mut Isolate, MaybeLocal<Object>>>::destroy(&*this)
    }
}

impl rt::Destroy for OnceAction_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceAction_2) { OnceAction_2::destroy(&*this) }
}

impl rt::Destroy for OnceAction<function_2<*mut Node, Reduction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceAction<function_2<*mut Node, Reduction>>) {
        OnceAction::<function_2<*mut Node, Reduction>>::destroy(&*this)
    }
}

impl rt::Destroy for OnceAction<function_6> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceAction<function_6>) { OnceAction::<function_6>::destroy(&*this) }
}

impl ValueProducer<Reduction> {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ValueProducerVtable<Reduction>>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(VALUE_PRODUCER_VTABLE)), _of: PhantomData } }
}

impl ValueProducer<Ptr<i8>> {
    #[inline(always)]
    pub unsafe fn produce_str(&self) -> Ptr<i8> {
        Ptr::new(((*self.p().cast::<Ptr<ValueProducerVtable<Ptr<i8>, *const i8>>>()).produce)(self.p().raw()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedValueProducer {
    pub base: ValueProducer<Reduction>,
    pub value: Reduction,
}

rt::derives!(FixedValueProducer, base: ValueProducer<Reduction>);

impl FixedValueProducer {
    #[inline]
    pub unsafe fn new(value: Reduction) -> Self {
        let mut this = Self { base: ValueProducer::<Reduction>::new(), value };
        this.vptr = Ptr::new(rt::table!(FIXED_VALUE_PRODUCER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn produce(&self) -> Reduction { self.value }

    #[inline]
    pub unsafe fn destroy(&self) { ValueProducer::<Reduction>::destroy(self); }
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
            p.delete();
        }
        *DEFAULT_VALUE_PRODUCER_REDUCTION.p().m() = rt::new_at(
            rt::operator_new(size_of::<FixedValueProducer>()).cast::<FixedValueProducer>(),
            FixedValueProducer::new(x),
        )
        .cast();
    }

    /// Unsets the default value for type T.
    #[inline]
    pub unsafe fn clear() {
        let p = *DEFAULT_VALUE_PRODUCER_REDUCTION.p();
        if !p.is_null() {
            p.delete();
        }
        *DEFAULT_VALUE_PRODUCER_REDUCTION.p().m() = Ptr::null();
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
            (*DEFAULT_VALUE_PRODUCER_REDUCTION.p()).cast::<FixedValueProducer>().produce()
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
            (*DEFAULT_VALUE_PRODUCER_BOOL.p()).produce()
        }
    }
}

impl DefaultValue<Ptr<i8>> {
    #[inline]
    pub unsafe fn is_set() -> bool { !(*DEFAULT_VALUE_PRODUCER_STR.p()).is_null() }

    #[inline]
    pub unsafe fn get() -> Ptr<i8> {
        if (*DEFAULT_VALUE_PRODUCER_STR.p()).is_null() {
            BuiltInDefaultValuePtr::get()
        } else {
            (*DEFAULT_VALUE_PRODUCER_STR.p()).produce_str()
        }
    }
}

impl DefaultValue<optional_2<EmbedderStackState>> {
    #[inline]
    pub unsafe fn is_set() -> bool { !(*DEFAULT_VALUE_PRODUCER_EMBEDDER_STACK_STATE.p()).is_null() }

    #[inline]
    pub unsafe fn get() -> optional_2<EmbedderStackState> {
        if (*DEFAULT_VALUE_PRODUCER_EMBEDDER_STACK_STATE.p()).is_null() {
            BuiltInDefaultValue::<optional_2<EmbedderStackState>>::get()
        } else {
            (*DEFAULT_VALUE_PRODUCER_EMBEDDER_STACK_STATE.p()).produce()
        }
    }
}

impl DefaultValue<optional_2<i32>> {
    #[inline]
    pub unsafe fn is_set() -> bool { !(*DEFAULT_VALUE_PRODUCER_I32.p()).is_null() }

    #[inline]
    pub unsafe fn get() -> optional_2<i32> {
        if (*DEFAULT_VALUE_PRODUCER_I32.p()).is_null() {
            BuiltInDefaultValue::<optional_2<i32>>::get()
        } else {
            (*DEFAULT_VALUE_PRODUCER_I32.p()).produce()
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
            (*DEFAULT_VALUE_PRODUCER_USIZE.p()).produce()
        }
    }
}

impl DefaultValue<Maybe<bool>> {
    #[inline]
    pub unsafe fn is_set() -> bool { !(*DEFAULT_VALUE_PRODUCER_BOOL_MAYBE.p()).is_null() }

    #[inline]
    pub unsafe fn get() -> Maybe<bool> {
        if (*DEFAULT_VALUE_PRODUCER_BOOL_MAYBE.p()).is_null() {
            BuiltInDefaultValue::<Maybe<bool>>::get()
        } else {
            (*DEFAULT_VALUE_PRODUCER_BOOL_MAYBE.p()).produce()
        }
    }
}

impl DefaultValue<Maybe<u32>> {
    #[inline]
    pub unsafe fn is_set() -> bool { !(*DEFAULT_VALUE_PRODUCER_U32.p()).is_null() }

    #[inline]
    pub unsafe fn get() -> Maybe<u32> {
        if (*DEFAULT_VALUE_PRODUCER_U32.p()).is_null() {
            BuiltInDefaultValue::<Maybe<u32>>::get()
        } else {
            (*DEFAULT_VALUE_PRODUCER_U32.p()).produce()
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
            (*DEFAULT_VALUE_PRODUCER_OBJECT.p()).produce()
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
            (*DEFAULT_VALUE_PRODUCER_SHARED_ARRAY_BUFFER.p()).produce()
        }
    }
}

pub static VALUE_PRODUCER_VTABLE: rt::Const<(rt::VTable<ValueProducerVtable<Reduction>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ValueProducerVtable::<Reduction, Reduction> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            produce: |p0| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static FIXED_VALUE_PRODUCER_VTABLE: rt::Const<(rt::VTable<FixedValueProducerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FixedValueProducerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            produce: |p0| unsafe { (*p0).produce() },
        },
    },));

pub static DEFAULT_VALUE_PRODUCER_BOOL: rt::Global<Ptr<ValueProducer<bool>>> = rt::Global::new(Ptr::null());

pub static DEFAULT_VALUE_PRODUCER_STR: rt::Global<Ptr<ValueProducer<Ptr<i8>>>> = rt::Global::new(Ptr::null());

pub static DEFAULT_VALUE_PRODUCER_EMBEDDER_STACK_STATE: rt::Global<Ptr<ValueProducer<optional_2<EmbedderStackState>>>> =
    rt::Global::new(Ptr::null());

pub static DEFAULT_VALUE_PRODUCER_I32: rt::Global<Ptr<ValueProducer<optional_2<i32>>>> = rt::Global::new(Ptr::null());

pub static DEFAULT_VALUE_PRODUCER_USIZE: rt::Global<Ptr<ValueProducer<usize>>> = rt::Global::new(Ptr::null());

pub static DEFAULT_VALUE_PRODUCER_BOOL_MAYBE: rt::Global<Ptr<ValueProducer<Maybe<bool>>>> =
    rt::Global::new(Ptr::null());

pub static DEFAULT_VALUE_PRODUCER_U32: rt::Global<Ptr<ValueProducer<Maybe<u32>>>> = rt::Global::new(Ptr::null());

pub static DEFAULT_VALUE_PRODUCER_OBJECT: rt::Global<Ptr<ValueProducer<MaybeLocal<Object>>>> =
    rt::Global::new(Ptr::null());

pub static DEFAULT_VALUE_PRODUCER_SHARED_ARRAY_BUFFER: rt::Global<Ptr<ValueProducer<MaybeLocal<SharedArrayBuffer>>>> =
    rt::Global::new(Ptr::null());

pub static DEFAULT_VALUE_PRODUCER_REDUCTION: rt::Global<Ptr<ValueProducer<Reduction>>> = rt::Global::new(Ptr::null());

impl Action<function_3<usize>> {
    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.fun.assign(other.fun.p());
        self.p()
    }
}

impl Action<function_6> {
    #[inline]
    pub unsafe fn destroy(&self) { self.fun.destroy(); }

    /// Performs the action.  Note that this method is const even though
    /// the corresponding method in ActionInterface is not.  The reason
    /// is that a const Action<F> means that it cannot be re-bound to
    /// another concrete action, not that the concrete action it binds to
    /// cannot change state.  (Think of the difference between a const
    /// pointer and a pointer to const.)
    #[inline]
    pub unsafe fn perform_fn(&self, args: tuple_0) {
        if self.is_do_default::<()>() {
            illegal_do_default(c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".p(), 795);
        }
        apply_tuple_2(self.fun.p(), args);
    }

    #[inline]
    pub unsafe fn init(&self, g: Ptr<ActionAdaptor<function_6>>, p2: false_type) {
        self.fun.assign_move_action_adaptor(g);
    }
}

impl Action_3 {
    #[inline]
    pub unsafe fn destroy(&self) { self.fun.destroy(); }

    /// Returns true if and only if this is the do_default() action.
    #[inline]
    pub unsafe fn is_do_default_fn(&self) -> bool { eq_node(self.fun.p(), Ptr::null()) }
}

impl Action<function_2<*mut FunctionRef<unsafe fn(usize) -> bool>>> {
    #[inline]
    pub unsafe fn perform_fn(&self, mut args: TupleFnFunctionRef) -> bool {
        if self.is_do_default_3() {
            illegal_do_default(c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".p(), 795);
        }
        apply_tuple(self.fun.p(), args.p())
    }
}

impl Action<function_3<*const i8>> {
    #[inline]
    pub unsafe fn perform_fn(&self, args: tuple_0) -> Ptr<i8> {
        if self.is_do_default::<Ptr<i8>>() {
            illegal_do_default(c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".p(), 795);
        }
        gmock_internal_utils::apply_tuple(self.fun.p(), args)
    }
}

/// An Action<R(Args...)> is a copyable and IMMUTABLE (except by assignment)
/// object that represents an action to be taken when a mock function of type
/// R(Args...) is called. The implementation of Action<T> is just a
/// std::shared_ptr to const ActionInterface<T>. Don't inherit from Action! You
/// can view an object implementing ActionInterface<F> as a concrete action
/// (including its current state), and an Action<F> object as a handle to it.
impl rt::Destroy for Action<function_2<*mut Isolate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<function_2<*mut Isolate>>) {
        Action::<function_2<*mut Isolate>>::destroy(&*this)
    }
}

impl rt::Destroy for Action<function_2<*mut FunctionRef<unsafe fn(usize) -> bool>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<function_2<*mut FunctionRef<unsafe fn(usize) -> bool>>>) {
        Action::<function_2<*mut FunctionRef<unsafe fn(usize) -> bool>>>::destroy(&*this)
    }
}

impl rt::Destroy for Action<function_3<*const i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<function_3<*const i8>>) { Action::<function_3<*const i8>>::destroy(&*this) }
}

impl rt::Destroy for Action<function_3<optional_2<EmbedderStackState>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<function_3<optional_2<EmbedderStackState>>>) {
        Action::<function_3<optional_2<EmbedderStackState>>>::destroy(&*this)
    }
}

impl rt::Destroy for Action<function_3<optional_2<i32>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<function_3<optional_2<i32>>>) {
        Action::<function_3<optional_2<i32>>>::destroy(&*this)
    }
}

impl rt::Destroy for Action<function_3<usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<function_3<usize>>) { Action::<function_3<usize>>::destroy(&*this) }
}

impl rt::Destroy for Action<function_17> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<function_17>) { Action::<function_17>::destroy(&*this) }
}

impl rt::Destroy for Action<function_18> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<function_18>) { Action::<function_18>::destroy(&*this) }
}

impl rt::Destroy for Action<function_2<*mut Isolate, MaybeLocal<Object>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<function_2<*mut Isolate, MaybeLocal<Object>>>) {
        Action::<function_2<*mut Isolate, MaybeLocal<Object>>>::destroy(&*this)
    }
}

impl rt::Destroy for Action_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action_2) { Action_2::destroy(&*this) }
}

impl rt::Destroy for Action<function_2<*mut Node, Reduction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<function_2<*mut Node, Reduction>>) {
        Action::<function_2<*mut Node, Reduction>>::destroy(&*this)
    }
}

impl rt::Destroy for Action<function_6> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<function_6>) { Action::<function_6>::destroy(&*this) }
}

impl rt::Destroy for Action<function<*const __policy_storage, i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<function<*const __policy_storage, i32>>) {
        Action::<function<*const __policy_storage, i32>>::destroy(&*this)
    }
}

impl rt::Destroy for Action<function<*const __policy_storage, *mut GCConfig>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<function<*const __policy_storage, *mut GCConfig>>) {
        Action::<function<*const __policy_storage, *mut GCConfig>>::destroy(&*this)
    }
}

impl rt::Destroy for Action<function<*const __policy_storage, f64>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<function<*const __policy_storage, f64>>) {
        Action::<function<*const __policy_storage, f64>>::destroy(&*this)
    }
}

impl rt::Destroy for Action<function_29> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<function_29>) { Action::<function_29>::destroy(&*this) }
}

impl rt::Destroy for Action<function_30> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<function_30>) { Action::<function_30>::destroy(&*this) }
}

impl rt::Destroy for Action<function_31> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<function_31>) { Action::<function_31>::destroy(&*this) }
}

impl rt::Destroy for Action<function<*const __policy_storage, usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<function<*const __policy_storage, usize>>) {
        Action::<function<*const __policy_storage, usize>>::destroy(&*this)
    }
}

impl rt::Destroy for Action<function<*const __policy_storage, *mut Node>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<function<*const __policy_storage, *mut Node>>) {
        Action::<function<*const __policy_storage, *mut Node>>::destroy(&*this)
    }
}

impl rt::Destroy for Action<function_5<*const __policy_storage, *mut Node, *mut Node>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<function_5<*const __policy_storage, *mut Node, *mut Node>>) {
        Action::<function_5<*const __policy_storage, *mut Node, *mut Node>>::destroy(&*this)
    }
}

impl rt::Destroy for Action<function_7<*mut Node, *mut Node, u32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<function_7<*mut Node, *mut Node, u32>>) {
        Action::<function_7<*mut Node, *mut Node, u32>>::destroy(&*this)
    }
}

impl rt::Destroy for Action_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action_3) { Action_3::destroy(&*this) }
}

impl ImplState<i32, usize> {
    #[inline]
    pub unsafe fn construct(&self, input_value_in: i32) {
        self.m().input_value = input_value_in;
        self.m().value = self.input_value as usize;
    }
}

impl ImplState<Local<SharedArrayBuffer>, MaybeLocal<SharedArrayBuffer>> {
    #[inline]
    pub unsafe fn construct(&self, input_value_in: Local<SharedArrayBuffer>) {
        self.m().input_value = input_value_in;
        self.m().value = implicit_cast_(MaybeLocal::from_local(self.input_value));
    }
}

impl ImplState<Maybe<u32>, Maybe<u32>> {
    #[inline]
    pub unsafe fn construct(&self, input_value_in: Maybe<u32>) {
        self.m().input_value = input_value_in;
        self.m().value = implicit_cast_(self.input_value);
    }
}

impl OnceImpl<i32, usize> {
    #[inline]
    pub unsafe fn call_usize(&self) -> usize { *self.input_value.deref() as usize }
}
