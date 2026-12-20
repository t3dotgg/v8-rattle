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

use crate::include::v8_isolate::Isolate;
use crate::lib::functional::{__policy_storage, function, function_2, function_3, function_4, function_5, function_7};
use crate::lib::string::string;
use crate::lib::tuple::{get_ptr_tuple, tuple, tuple_0, tuple_1_2};
use crate::lib::utility::{integer_sequence, integer_sequence_0, integer_sequence_1, integer_sequence_2};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{Apply, ApplyIsolate};
use std::ptr;
#[cfg(feature = "testing")]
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
use crate::test_::unittests::copies::lib::tuple::{TupleFnFunctionRef, TupleIsolateU32};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{apply_impl_fn,
apply_impl_node_2, apply_impl_node_3, apply_impl_task, apply_node};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_array_buffer::SharedArrayBuffer;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::{Local, MaybeLocal};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::Maybe;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::Task;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_source_location::SourceLocation;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::function_9;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{default_delete, unique_ptr};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::{tuple_2, tuple_4};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::functional::function_ref::FunctionRef;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::node::Node;

/// This interface knows how to report a Google Mock failure (either
/// non-fatal or fatal).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FailureReporterInterface {
    pub vptr: *const rt::Table,
}

impl FailureReporterInterface {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(FAILURE_REPORTER_INTERFACE_VTABLE) } }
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
    pub unsafe fn destroy(this: *mut Self) {}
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
            destroy: FailureReporterInterface::destroy,
            delete: |p0| unsafe {
                FailureReporterInterface::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            report_failure: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        },
    },));

/// Asserts that condition is true; aborts the process with the given
/// message if condition is false.  We cannot use LOG(FATAL) or CHECK()
/// as Google Mock might be used to mock the log sink itself.  We
/// inline this function to prevent it from showing up in the stack
/// trace.
#[cfg(feature = "testing")]
#[inline]
pub unsafe fn assert_(condition: bool, file: *const i8, line: i32, msg: *const string) {
    if !condition {
        GoogleTestFailureReporter::report_failure(
            get_failure_reporter() as *mut GoogleTestFailureReporter,
            FailureType::Fatal,
            file,
            line,
            msg,
        );
    }
}

/// Verifies that condition is true; generates a non-fatal failure if
/// condition is false.
#[cfg(feature = "testing")]
#[inline]
pub unsafe fn expect(condition: bool, file: *const i8, line: i32, msg: *const string) {
    if !condition {
        GoogleTestFailureReporter::report_failure(
            get_failure_reporter() as *mut GoogleTestFailureReporter,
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

pub unsafe fn apply_impl_ptr<T: Copy, U: Copy>(
    f: *const function_3<*mut T, U>,
    args: *mut tuple_1_2<*mut T>,
    p3: integer_sequence_1,
) -> U {
    function_3::call(f, *get_ptr_tuple(args))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn apply_impl<T: Copy>(f: *const function_2<T>, args: tuple_0, p3: integer_sequence_0<usize>) -> T {
    function_2::call(f)
}

#[cfg(feature = "unittests")]
pub unsafe fn apply_impl_isolate<T: Copy, U: Copy>(
    f: *const function_4<*mut Isolate, *mut Local<T>, Maybe<U>>,
    args: *mut TupleIsolateLocal<Local<T>>,
    p3: integer_sequence_2<usize>,
) -> Maybe<U> {
    function_4::call_3(f, *get_local_0(args), *get_local_1(args))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn apply_impl_tuple<Tuple: Copy, T: Copy>(
    f: *const function<*const __policy_storage, T>,
    args: *mut Tuple,
    p3: integer_sequence_1,
) where
    *mut Tuple: Get<T>,
{
    function::call_2(f, *<*mut Tuple as Get<T>>::get(args));
}

#[cfg(feature = "unittests")]
pub unsafe fn apply_impl_unique_ptr<T: Copy>(
    f: *const function_5<*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation>,
    args: *mut TupleUniquePtr<unique_ptr<T, default_delete<T>>>,
    p3: integer_sequence_2<usize>,
) where
    unique_ptr<T, default_delete<T>>: rt::Destroy,
{
    function_5::<*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation>::call(
        f,
        unique_ptr::new_move(get_source_location_0(args)),
        get_source_location_1(args),
    );
}

pub trait Get<_Tp0>: Sized {
    unsafe fn get(__t: Self) -> *mut _Tp0;
}

impl<T: Copy, U: Copy> ApplyImpl<tuple_1_2<*mut T>, U> for *const function_3<*mut T, U> {
    #[inline(always)]
    unsafe fn apply_impl(f: Self, args: *mut tuple_1_2<*mut T>, p3: integer_sequence_1) -> U {
        apply_impl_ptr::<T, U>(f, args, p3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*const function_3<*mut FunctionRef<unsafe fn(usize) -> bool>> as ApplyImpl<TupleFnFunctionRef, bool>: apply_impl(f: Self, args: *mut TupleFnFunctionRef, p3: integer_sequence_1) -> bool = apply_impl_fn);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ApplyImpl_2<TupleIsolateLocal<Local<T>>, Maybe<U>>
    for *const function_4<*mut Isolate, *mut Local<T>, Maybe<U>>
{
    #[inline(always)]
    unsafe fn apply_impl(f: Self, args: *mut TupleIsolateLocal<Local<T>>, p3: integer_sequence_2<usize>) -> Maybe<U> {
        apply_impl_isolate::<T, U>(f, args, p3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*const function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>> as ApplyImpl_2<TupleIsolateU32, MaybeLocal<SharedArrayBuffer>>: apply_impl(f: Self, args: *mut TupleIsolateU32, p3: integer_sequence_2<usize>) -> MaybeLocal<SharedArrayBuffer> = gmock_internal_utils::apply_impl_isolate);

#[cfg(feature = "unittests")]
impl<T: Copy> ApplyImplIdleTask<TupleUniquePtr<unique_ptr<T, default_delete<T>>>>
    for *const function_5<*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation>
where
    unique_ptr<T, default_delete<T>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn apply_impl(
        f: Self,
        args: *mut TupleUniquePtr<unique_ptr<T, default_delete<T>>>,
        p3: integer_sequence_2<usize>,
    ) {
        apply_impl_unique_ptr::<T>(f, args, p3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*const function_31 as ApplyImplTask<unique_ptr<Task, default_delete<Task>>, f64, *const SourceLocation, TupleTask>: apply_impl(f: Self, args: *mut TupleTask, p3: integer_sequence<usize>) = apply_impl_task);
#[cfg(feature = "unittests")]
rt::forward!(*const function_5<*const __policy_storage, *mut Node, *mut Node> as ApplyImplIdleTask<tuple_2<*mut Node, *mut Node>>: apply_impl(f: Self, args: *mut tuple_2<*mut Node, *mut Node>, p3: integer_sequence_2<usize>) = apply_impl_node_2);
#[cfg(feature = "unittests")]
rt::forward!(*const function_7<*mut Node, *mut Node, u32> as ApplyImplTask<*mut Node, *mut Node, u32, tuple<*mut Node, *mut Node, u32>>: apply_impl(f: Self, args: *mut tuple<*mut Node, *mut Node, u32>, p3: integer_sequence<usize>) = apply_impl_node_3);

pub trait ApplyImpl<Tuple, T>: Sized {
    unsafe fn apply_impl(f: Self, args: *mut Tuple, p3: integer_sequence_1) -> T;
}

pub trait ApplyImpl_2<Tuple, T>: Sized {
    unsafe fn apply_impl(f: Self, args: *mut Tuple, p3: integer_sequence_2<usize>) -> T;
}

pub trait ApplyImplIdleTask<Tuple>: Sized {
    unsafe fn apply_impl(f: Self, args: *mut Tuple, p3: integer_sequence_2<usize>);
}

pub trait ApplyImplTask<T, U, V, Tuple>: Sized {
    unsafe fn apply_impl(f: Self, args: *mut Tuple, p3: integer_sequence<usize>);
}

/// Apply the function to a tuple of arguments.
pub unsafe fn apply<Tuple: Copy, T: Copy, U: Copy>(f: *const function_3<*mut T, U>, args: *mut Tuple) -> U
where
    *const function_3<*mut T, U>: ApplyImpl<Tuple, U>,
{
    <*const function_3<*mut T, U> as ApplyImpl<Tuple, U>>::apply_impl(f, args, rt::zeroed!(integer_sequence_1))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn apply_tuple_4<T: Copy>(f: *const function_2<T>, args: tuple_0) -> T {
    apply_impl(f, args, rt::zeroed!(integer_sequence_0<usize>))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn apply_isolate<Tuple: Copy, T: Copy, U: Copy>(
    f: *const function_4<*mut Isolate, T, U>,
    args: *mut Tuple,
) -> U
where
    *const function_4<*mut Isolate, T, U>: ApplyImpl_2<Tuple, U>,
{
    <*const function_4<*mut Isolate, T, U> as ApplyImpl_2<Tuple, U>>::apply_impl(
        f,
        args,
        rt::zeroed!(integer_sequence_2<usize>),
    )
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn apply_tuple<Tuple: Copy, T: Copy>(f: *const function<*const __policy_storage, T>, args: *mut Tuple)
where
    *mut Tuple: Get<T>,
{
    apply_impl_tuple(f, args, rt::zeroed!(integer_sequence_1));
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn apply_tuple_2<Tuple: Copy, T: Copy, U: Copy>(
    f: *const function_5<*const __policy_storage, *mut T, U>,
    args: *mut Tuple,
) where
    *const function_5<*const __policy_storage, *mut T, U>: ApplyImplIdleTask<Tuple>,
{
    <*const function_5<*const __policy_storage, *mut T, U> as ApplyImplIdleTask<Tuple>>::apply_impl(
        f,
        args,
        rt::zeroed!(integer_sequence_2<usize>),
    );
}

pub unsafe fn apply_tuple_3<T: Copy, U: Copy, V: Copy, W: Copy>(
    f: *const function_7<*mut T, U, V>,
    args: *mut tuple<W, U, V>,
) where
    *const function_7<*mut T, U, V>: ApplyImplTask<W, U, V, tuple<W, U, V>>,
{
    <*const function_7<*mut T, U, V> as ApplyImplTask<W, U, V, tuple<W, U, V>>>::apply_impl(
        f,
        args,
        rt::zeroed!(integer_sequence<usize>),
    );
}

impl<Tuple: Copy, U: Copy, T: Copy> ApplyIsolate<Tuple, U> for *const function_3<*mut T, U>
where
    Self: ApplyImpl<Tuple, U>,
{
    #[inline(always)]
    unsafe fn apply(f: Self, args: *mut Tuple) -> U { apply::<Tuple, T, U>(f, args) }
}

#[cfg(not(feature = "libv8.so"))]
impl<Tuple: Copy, U: Copy, T: Copy> ApplyIsolate<Tuple, U> for *const function_4<*mut Isolate, T, U>
where
    Self: ApplyImpl_2<Tuple, U>,
{
    #[inline(always)]
    unsafe fn apply(f: Self, args: *mut Tuple) -> U { apply_isolate::<Tuple, T, U>(f, args) }
}

#[cfg(not(feature = "libv8.so"))]
impl<Tuple: Copy, T: Copy> Apply<Tuple> for *const function<*const __policy_storage, T>
where
    *mut Tuple: Get<T>,
{
    #[inline(always)]
    unsafe fn apply(f: Self, args: *mut Tuple) { apply_tuple::<Tuple, T>(f, args) }
}

#[cfg(not(feature = "libv8.so"))]
impl<Tuple: Copy, T: Copy, U: Copy> Apply<Tuple> for *const function_5<*const __policy_storage, *mut T, U>
where
    Self: ApplyImplIdleTask<Tuple>,
{
    #[inline(always)]
    unsafe fn apply(f: Self, args: *mut Tuple) { apply_tuple_2::<Tuple, T, U>(f, args) }
}

impl<W: Copy, U: Copy, V: Copy, T: Copy> Apply<tuple<W, U, V>> for *const function_7<*mut T, U, V>
where
    Self: ApplyImplTask<W, U, V, tuple<W, U, V>>,
{
    #[inline(always)]
    unsafe fn apply(f: Self, args: *mut tuple<W, U, V>) { apply_tuple_3::<T, U, V, W>(f, args) }
}

#[cfg(feature = "unittests")]
rt::forward!(*const function_9<*mut Node, *mut Node, *mut Node, *mut Node> as Apply<tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>>: apply(f: Self, args: *mut tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>) = apply_node);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Function {
    pub _empty: u8,
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../../../../embed/third_party/googletest/src/googlemock/include/gmock/internal/gmock_internal_utils.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
