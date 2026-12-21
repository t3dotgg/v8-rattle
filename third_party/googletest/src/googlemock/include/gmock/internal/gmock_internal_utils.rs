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
// From third_party/googletest/src/googlemock/include/gmock/internal/gmock-internal-utils.h

use std::ptr;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_platform::Task;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{
    __policy_storage, function, function_2, function_3, function_4, function_5, function_7, function_9,
};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::string::string;
use crate::lib::tuple::{get_ptr_tuple, tuple, tuple_0, tuple_1, tuple_1_3, tuple_2, tuple_4};
use crate::lib::utility::{integer_sequence, integer_sequence_1, integer_sequence_2, integer_sequence_3};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::compiler::node::Node;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{Apply, ApplyIsolate};
use crate::third_party::googletest::src::googlemock::src::gmock_internal_utils::{
    GoogleTestFailureReporter, get_failure_reporter,
};
#[cfg(feature = "unittests")]
use crate::lib::functional::function_31;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    TupleIsolateLocal, TupleTask, TupleUniquePtr, get_local_0, get_local_1, get_source_location_0,
    get_source_location_1,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleEmbedderStackState, TupleF64, TupleFnFunctionRef, TupleGCConfig, TupleIsolateU32,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{apply_impl_embedder_stack_state,
    apply_impl_f64, apply_impl_fn, apply_impl_gc_config, apply_impl_node_0, apply_impl_node_2, apply_impl_node_3, apply_impl_task,
apply_impl_usize, apply_node};
use rt::{Place as _, Ptr, Text as _};

/// This interface knows how to report a Google Mock failure (either
/// non-fatal or fatal).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FailureReporterInterface {
    pub vptr: Ptr<rt::Table>,
}

impl FailureReporterInterface {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(FAILURE_REPORTER_INTERFACE_VTABLE)) } }
}

/// The type of a failure (either non-fatal or fatal).
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FailureType {
    Nonfatal,
    Fatal,
}

impl FailureType {
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::Fatal as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl FailureReporterInterface {
    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FailureReporterInterfaceVtable {
    pub destroy: unsafe fn(*mut FailureReporterInterface),
    pub delete: unsafe fn(*mut FailureReporterInterface),
    pub report_failure: unsafe fn(*mut FailureReporterInterface, u32, *const i8, i32, *const string),
}

pub static FAILURE_REPORTER_INTERFACE_VTABLE: rt::Const<(rt::VTable<FailureReporterInterfaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FailureReporterInterfaceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            report_failure: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        },
    },));

/// Asserts that condition is true; aborts the process with the given
/// message if condition is false.  We cannot use LOG(FATAL) or CHECK()
/// as Google Mock might be used to mock the log sink itself.  We
/// inline this function to prevent it from showing up in the stack
/// trace.
#[inline]
pub unsafe fn assert_(condition: bool, file: Ptr<i8>, line: i32, msg: Ptr<string>) {
    if !condition {
        get_failure_reporter().cast::<GoogleTestFailureReporter>().report_failure(FailureType::Fatal, file, line, msg);
    }
}

/// Verifies that condition is true; generates a non-fatal failure if
/// condition is false.
#[inline]
pub unsafe fn expect(condition: bool, file: Ptr<i8>, line: i32, msg: Ptr<string>) {
    if !condition {
        get_failure_reporter().cast::<GoogleTestFailureReporter>().report_failure(
            FailureType::Nonfatal,
            file,
            line,
            msg,
        );
    }
}

/// Severity level of a log.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LogSeverity {
    Info = 0,
    Warning = 1,
}

// Valid values for the --gmock_verbose flag.

/// All logs (informational and warnings) are printed.
pub static INFO_VERBOSITY: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"info"));

/// Only warnings are printed.
pub static WARNING_VERBOSITY: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"warning"));

/// No logs are printed.
pub static ERROR_VERBOSITY: rt::Const<[i8; 6]> = rt::Const::new(rt::chars(b"error"));

/// A marker class that is used to resolve parameterless expectations to the
/// correct overload. This must not be instantiable, to prevent client code from
/// accidentally resolving to the overload; for example:
///
///    ON_CALL(mock, Method({}, nullptr))...
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithoutMatchers {
    pub _empty: u8,
}

pub unsafe fn apply_impl<T: Copy, U: Copy>(
    f: Ptr<function_2<*mut T, U>>,
    args: Ptr<tuple_1<Ptr<T>>>,
    p3: integer_sequence_1,
) -> U {
    f.call_2::<_, U>(*get_ptr_tuple(args))
}

pub unsafe fn apply_impl_tuple<T: Copy>(f: Ptr<function_3<T>>, args: tuple_0, p3: integer_sequence<usize>) -> T {
    f.call()
}

#[cfg(feature = "unittests")]
pub unsafe fn apply_impl_isolate<T: Copy, U: Copy>(
    f: Ptr<function_4<*mut Isolate, *mut Local<T>, Maybe<U>>>,
    args: Ptr<TupleIsolateLocal<Local<T>>>,
    p3: integer_sequence_2<usize>,
) -> Maybe<U> {
    f.call_3(*get_local_0(args), *get_local_1(args))
}

#[cfg(feature = "unittests")]
pub unsafe fn apply_impl_unique_ptr_tuple<T: Copy>(
    f: Ptr<function_5<*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation>>,
    args: Ptr<TupleUniquePtr<unique_ptr<T, default_delete<T>>>>,
    p3: integer_sequence_2<usize>,
) where
    unique_ptr<T, default_delete<T>>: rt::Destroy,
{
    f.call_unique_ptr(unique_ptr::new_move(get_source_location_0(args)), get_source_location_1(args));
}

impl<T: Copy, U: Copy> ApplyImplIsolate<tuple_1<Ptr<T>>, U> for Ptr<function_2<*mut T, U>> {
    #[inline(always)]
    unsafe fn apply_impl(f: Self, args: Ptr<tuple_1<Ptr<T>>>, p3: integer_sequence_1) -> U {
        apply_impl::<T, U>(f, args, p3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<function_2<*mut FunctionRef<unsafe fn(usize) -> bool>>> as ApplyImplIsolate<TupleFnFunctionRef, bool>: apply_impl(f: Self, args: Ptr<TupleFnFunctionRef>, p3: integer_sequence_1) -> bool = apply_impl_fn);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ApplyImplIsolate_2<TupleIsolateLocal<Local<T>>, Maybe<U>>
    for Ptr<function_4<*mut Isolate, *mut Local<T>, Maybe<U>>>
{
    #[inline(always)]
    unsafe fn apply_impl(f: Self, args: Ptr<TupleIsolateLocal<Local<T>>>, p3: integer_sequence_2<usize>) -> Maybe<U> {
        apply_impl_isolate::<T, U>(f, args, p3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>> as ApplyImplIsolate_2<TupleIsolateU32, MaybeLocal<SharedArrayBuffer>>: apply_impl(f: Self, args: Ptr<TupleIsolateU32>, p3: integer_sequence_2<usize>) -> MaybeLocal<SharedArrayBuffer> = gmock_internal_utils::apply_impl_isolate);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<function<*const __policy_storage, i32>> as ApplyImpl<TupleEmbedderStackState>: apply_impl(f: Self, args: Ptr<TupleEmbedderStackState>, p3: integer_sequence_1) = apply_impl_embedder_stack_state);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<function<*const __policy_storage, *mut GCConfig>> as ApplyImpl<TupleGCConfig>: apply_impl(f: Self, args: Ptr<TupleGCConfig>, p3: integer_sequence_1) = apply_impl_gc_config);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<function<*const __policy_storage, f64>> as ApplyImpl<TupleF64>: apply_impl(f: Self, args: Ptr<TupleF64>, p3: integer_sequence_1) = apply_impl_f64);

#[cfg(feature = "unittests")]
impl<T: Copy> ApplyImplIdleTask<TupleUniquePtr<unique_ptr<T, default_delete<T>>>>
    for Ptr<function_5<*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation>>
where
    unique_ptr<T, default_delete<T>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn apply_impl(
        f: Self,
        args: Ptr<TupleUniquePtr<unique_ptr<T, default_delete<T>>>>,
        p3: integer_sequence_2<usize>,
    ) {
        apply_impl_unique_ptr_tuple::<T>(f, args, p3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<function_31> as ApplyImplTask<unique_ptr<Task, default_delete<Task>>, f64, Ptr<SourceLocation>, TupleTask>: apply_impl(f: Self, args: Ptr<TupleTask>, p3: integer_sequence_3<usize>) = apply_impl_task);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<function<*const __policy_storage, usize>> as ApplyImpl<tuple_1_3>: apply_impl(f: Self, args: Ptr<tuple_1_3>, p3: integer_sequence_1) = apply_impl_usize);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<function<*const __policy_storage, *mut Node>> as ApplyImpl<tuple_1<Ptr<Node>>>: apply_impl(f: Self, args: Ptr<tuple_1<Ptr<Node>>>, p3: integer_sequence_1) = apply_impl_node_0);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<function_5<*const __policy_storage, *mut Node, *mut Node>> as ApplyImplIdleTask<tuple_2<Ptr<Node>, Ptr<Node>>>: apply_impl(f: Self, args: Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>, p3: integer_sequence_2<usize>) = apply_impl_node_2);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<function_7<*mut Node, *mut Node, u32>> as ApplyImplTask<Ptr<Node>, Ptr<Node>, u32, tuple<Ptr<Node>, Ptr<Node>, u32>>: apply_impl(f: Self, args: Ptr<tuple<Ptr<Node>, Ptr<Node>, u32>>, p3: integer_sequence_3<usize>) = apply_impl_node_3);

pub trait ApplyImplIsolate<Tuple, T>: Sized {
    unsafe fn apply_impl(f: Self, args: Ptr<Tuple>, p3: integer_sequence_1) -> T;
}

pub trait ApplyImplIsolate_2<Tuple, T>: Sized {
    unsafe fn apply_impl(f: Self, args: Ptr<Tuple>, p3: integer_sequence_2<usize>) -> T;
}

pub trait ApplyImpl<Tuple>: Sized {
    unsafe fn apply_impl(f: Self, args: Ptr<Tuple>, p3: integer_sequence_1);
}

pub trait ApplyImplIdleTask<Tuple>: Sized {
    unsafe fn apply_impl(f: Self, args: Ptr<Tuple>, p3: integer_sequence_2<usize>);
}

pub trait ApplyImplTask<T, U, V, Tuple>: Sized {
    unsafe fn apply_impl(f: Self, args: Ptr<Tuple>, p3: integer_sequence_3<usize>);
}

/// Apply the function to a tuple of arguments.
pub unsafe fn apply_tuple<Tuple: Copy, T: Copy, U: Copy>(f: Ptr<function_2<*mut T, U>>, args: Ptr<Tuple>) -> U
where
    Ptr<function_2<*mut T, U>>: ApplyImplIsolate<Tuple, U>,
{
    <Ptr<function_2<*mut T, U>> as ApplyImplIsolate<Tuple, U>>::apply_impl(f, args, rt::zeroed!(integer_sequence_1))
}

pub unsafe fn apply_tuple_4<T: Copy>(f: Ptr<function_3<T>>, args: tuple_0) -> T {
    apply_impl_tuple(f, args, rt::zeroed!(integer_sequence<usize>))
}

pub unsafe fn apply_isolate<Tuple: Copy, T: Copy, U: Copy>(
    f: Ptr<function_4<*mut Isolate, T, U>>,
    args: Ptr<Tuple>,
) -> U
where
    Ptr<function_4<*mut Isolate, T, U>>: ApplyImplIsolate_2<Tuple, U>,
{
    <Ptr<function_4<*mut Isolate, T, U>> as ApplyImplIsolate_2<Tuple, U>>::apply_impl(
        f,
        args,
        rt::zeroed!(integer_sequence_2<usize>),
    )
}

pub unsafe fn apply<Tuple: Copy, T: Copy>(f: Ptr<function<*const __policy_storage, T>>, args: Ptr<Tuple>)
where
    Ptr<function<*const __policy_storage, T>>: ApplyImpl<Tuple>,
{
    <Ptr<function<*const __policy_storage, T>> as ApplyImpl<Tuple>>::apply_impl(
        f,
        args,
        rt::zeroed!(integer_sequence_1),
    );
}

pub unsafe fn apply_tuple_2<Tuple: Copy, T: Copy, U: Copy>(
    f: Ptr<function_5<*const __policy_storage, *mut T, U>>,
    args: Ptr<Tuple>,
) where
    Ptr<function_5<*const __policy_storage, *mut T, U>>: ApplyImplIdleTask<Tuple>,
{
    <Ptr<function_5<*const __policy_storage, *mut T, U>> as ApplyImplIdleTask<Tuple>>::apply_impl(
        f,
        args,
        rt::zeroed!(integer_sequence_2<usize>),
    );
}

pub unsafe fn apply_tuple_3<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    f: Ptr<function_7<*mut T, U, V>>,
    args: Ptr<tuple<W, X, Y>>,
) where
    Ptr<function_7<*mut T, U, V>>: ApplyImplTask<W, X, Y, tuple<W, X, Y>>,
{
    <Ptr<function_7<*mut T, U, V>> as ApplyImplTask<W, X, Y, tuple<W, X, Y>>>::apply_impl(
        f,
        args,
        rt::zeroed!(integer_sequence_3<usize>),
    );
}

impl<Tuple: Copy, U: Copy, T: Copy> ApplyIsolate<Tuple, U> for Ptr<function_2<*mut T, U>>
where
    Self: ApplyImplIsolate<Tuple, U>,
{
    #[inline(always)]
    unsafe fn apply(f: Self, args: Ptr<Tuple>) -> U { apply_tuple::<Tuple, T, U>(f, args) }
}

impl<Tuple: Copy, U: Copy, T: Copy> ApplyIsolate<Tuple, U> for Ptr<function_4<*mut Isolate, T, U>>
where
    Self: ApplyImplIsolate_2<Tuple, U>,
{
    #[inline(always)]
    unsafe fn apply(f: Self, args: Ptr<Tuple>) -> U { apply_isolate::<Tuple, T, U>(f, args) }
}

impl<Tuple: Copy, T: Copy> Apply<Tuple> for Ptr<function<*const __policy_storage, T>>
where
    Self: ApplyImpl<Tuple>,
{
    #[inline(always)]
    unsafe fn apply(f: Self, args: Ptr<Tuple>) { apply::<Tuple, T>(f, args) }
}

impl<Tuple: Copy, T: Copy, U: Copy> Apply<Tuple> for Ptr<function_5<*const __policy_storage, *mut T, U>>
where
    Self: ApplyImplIdleTask<Tuple>,
{
    #[inline(always)]
    unsafe fn apply(f: Self, args: Ptr<Tuple>) { apply_tuple_2::<Tuple, T, U>(f, args) }
}

impl<W: Copy, X: Copy, Y: Copy, T: Copy, U: Copy, V: Copy> Apply<tuple<W, X, Y>> for Ptr<function_7<*mut T, U, V>>
where
    Self: ApplyImplTask<W, X, Y, tuple<W, X, Y>>,
{
    #[inline(always)]
    unsafe fn apply(f: Self, args: Ptr<tuple<W, X, Y>>) { apply_tuple_3::<T, U, V, W, X, Y>(f, args) }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<function_9<*mut Node, *mut Node, *mut Node, *mut Node>> as Apply<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>: apply(f: Self, args: Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>) = apply_node);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Function {
    pub _empty: u8,
}
