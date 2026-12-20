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

use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function, function_2, function_3, function_4, function_5, function_7};
use crate::lib::memory::{UniquePtrTask, default_delete, unique_ptr};
use crate::lib::string::basic_string;
use crate::lib::tuple::{get_move, get_move_0_tuple_move_3, get_move_1, get_move_1_3, tuple, tuple_2, tuple_3, tuple_5};
use crate::lib::utility::{IntegerSequence0, IntegerSequenceUsize, integer_sequence, integer_sequence_2};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::compiler::node::Node;
use crate::third_party::googletest::src::googlemock::src::gmock_internal_utils::{
    GoogleTestFailureReporter, get_failure_reporter,
};
#[cfg(feature = "unittests")]
use crate::lib::functional::{function_111, function_112, function_113, function_15, function_44, function_78};
#[cfg(feature = "unittests")]
use crate::lib::tuple::{TupleF64Task, TupleFn, TupleNodePtrNodeNode_3, TupleNodePtrNodeU32};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{apply_impl_fn,
apply_impl_node_fn, apply_impl_node_node, apply_impl_task, apply_node};

/// This interface knows how to report a Google Mock failure (either
/// non-fatal or fatal).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FailureReporterInterface {
    pub vptr: *const rt::Table,
}

impl FailureReporterInterface {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const FAILURE_REPORTER_INTERFACE_VTABLE.0.0.slots as *const rt::Table }
    }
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
    pub const fn failure_type(number: u32) -> Self {
        if !matches!(number, 0..=1) {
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
    pub report_failure: unsafe fn(*mut FailureReporterInterface, u32, *const i8, i32, *const basic_string<i8>),
}

pub static FAILURE_REPORTER_INTERFACE_VTABLE: rt::Const<(rt::VTable<FailureReporterInterfaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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
#[inline]
pub unsafe fn assert_(condition: bool, file: *const i8, line: i32, msg: *const basic_string<i8>) {
    if !condition {
        let object = get_failure_reporter();
        GoogleTestFailureReporter::report_failure(
            object as *mut GoogleTestFailureReporter,
            FailureType::Fatal,
            file,
            line,
            msg,
        );
    }
}

/// Verifies that condition is true; generates a non-fatal failure if
/// condition is false.
#[inline]
pub unsafe fn expect(condition: bool, file: *const i8, line: i32, msg: *const basic_string<i8>) {
    if !condition {
        let object = get_failure_reporter();
        GoogleTestFailureReporter::report_failure(
            object as *mut GoogleTestFailureReporter,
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
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithoutMatchers {
    pub _empty: u8,
}

pub unsafe fn apply_impl_ptr_tuple<T: Copy, U: Copy>(
    f: *const function_3<*mut T, U>,
    args: *mut tuple<*mut T>,
    p3: IntegerSequenceUsize,
) -> U {
    function_3::<*mut T, U>::call(f, *get_move_0_tuple_move_3::<*mut T>(args))
}

pub trait ApplyImpl<T, U, Tuple>: Sized {
    unsafe fn apply_impl(f: Self, args: *mut Tuple, p3: IntegerSequenceUsize) -> U;
}

pub unsafe fn apply_impl<T: Copy>(f: *const function_2<T>, args: tuple_5, p3: integer_sequence<usize>) -> T {
    function_2::<T>::call(f)
}

pub unsafe fn apply_impl_isolate<T: Copy, U: Copy>(
    f: *const function_4<*mut Isolate, *mut Local<T>, Maybe<U>>,
    args: *mut tuple_2<*mut Isolate, Local<T>>,
    p3: IntegerSequence0<usize>,
) -> Maybe<U> {
    function_4::<*mut Isolate, *mut Local<T>, Maybe<U>>::call_3(
        f,
        *get_move::<*mut Isolate, Local<T>>(args),
        *get_move_1_3::<*mut Isolate, Local<T>>(args),
    )
}

pub trait ApplyImpl_2<T, U, Tuple>: Sized {
    unsafe fn apply_impl(f: Self, args: *mut Tuple, p3: IntegerSequence0<usize>) -> U;
}

pub unsafe fn apply_impl_tuple<T: Copy>(
    f: *const function<*const __policy_storage, T>,
    args: *mut tuple<T>,
    p3: IntegerSequenceUsize,
) {
    function::<*const __policy_storage, T>::call_3(f, *get_move_0_tuple_move_3::<T>(args));
}

#[cfg(feature = "unittests")]
pub unsafe fn apply_impl_unique_ptr_tuple<T: Copy>(
    f: *const function_5<*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation>,
    args: *mut tuple_2<unique_ptr<T, default_delete<T>>, *const SourceLocation>,
    p3: IntegerSequence0<usize>,
) where
    unique_ptr<T, default_delete<T>>: rt::Destroy,
{
    function_5::<*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation>::call_source_location(f, unique_ptr::<T, default_delete<T>>::new_move(get_move::<unique_ptr<T, default_delete<T>>, *const SourceLocation>(args)), get_move_1::<unique_ptr<T, default_delete<T>>, *const SourceLocation>(args));
}

pub trait ApplyImpl_3<T, U, Tuple>: Sized {
    unsafe fn apply_impl(f: Self, args: *mut Tuple, p3: IntegerSequence0<usize>);
}

pub trait ApplyImpl_4<T, U, V, Tuple>: Sized {
    unsafe fn apply_impl(f: Self, args: *mut Tuple, p3: integer_sequence_2<usize>);
}

impl<T: Copy, U: Copy> ApplyImpl<*mut T, U, tuple<*mut T>> for *const function_3<*mut T, U> {
    #[inline(always)]
    unsafe fn apply_impl(f: Self, args: *mut tuple<*mut T>, p3: IntegerSequenceUsize) -> U {
        apply_impl_ptr_tuple::<T, U>(f, args, p3)
    }
}

#[cfg(feature = "unittests")]
impl ApplyImpl<FunctionRef<unsafe fn(usize) -> bool>, bool, TupleFn> for *const function_15 {
    #[inline(always)]
    unsafe fn apply_impl(f: Self, args: *mut TupleFn, p3: IntegerSequenceUsize) -> bool { apply_impl_fn(f, args, p3) }
}

impl<T: Copy, U: Copy> ApplyImpl_2<Local<T>, Maybe<U>, tuple_2<*mut Isolate, Local<T>>>
    for *const function_4<*mut Isolate, *mut Local<T>, Maybe<U>>
{
    #[inline(always)]
    unsafe fn apply_impl(f: Self, args: *mut tuple_2<*mut Isolate, Local<T>>, p3: IntegerSequence0<usize>) -> Maybe<U> {
        apply_impl_isolate::<T, U>(f, args, p3)
    }
}

#[cfg(feature = "unittests")]
impl ApplyImpl_2<u32, MaybeLocal<SharedArrayBuffer>, tuple_2<*mut Isolate, u32>> for *const function_44 {
    #[inline(always)]
    unsafe fn apply_impl(
        f: Self,
        args: *mut tuple_2<*mut Isolate, u32>,
        p3: IntegerSequence0<usize>,
    ) -> MaybeLocal<SharedArrayBuffer> {
        gmock_internal_utils::apply_impl_isolate(f, args, p3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    ApplyImpl_3<
        unique_ptr<T, default_delete<T>>,
        *const SourceLocation,
        tuple_2<unique_ptr<T, default_delete<T>>, *const SourceLocation>,
    > for *const function_5<*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation>
where
    unique_ptr<T, default_delete<T>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn apply_impl(
        f: Self,
        args: *mut tuple_2<unique_ptr<T, default_delete<T>>, *const SourceLocation>,
        p3: IntegerSequence0<usize>,
    ) {
        apply_impl_unique_ptr_tuple::<T>(f, args, p3)
    }
}

#[cfg(feature = "unittests")]
impl ApplyImpl_4<UniquePtrTask, f64, *const SourceLocation, TupleF64Task> for *const function_78 {
    #[inline(always)]
    unsafe fn apply_impl(f: Self, args: *mut TupleF64Task, p3: integer_sequence_2<usize>) {
        apply_impl_task(f, args, p3)
    }
}

#[cfg(feature = "unittests")]
impl ApplyImpl_3<*mut Node, *mut Node, tuple_2<*mut Node, *mut Node>> for *const function_111 {
    #[inline(always)]
    unsafe fn apply_impl(f: Self, args: *mut tuple_2<*mut Node, *mut Node>, p3: IntegerSequence0<usize>) {
        apply_impl_node_node(f, args, p3)
    }
}

#[cfg(feature = "unittests")]
impl ApplyImpl_4<*mut Node, *mut Node, u32, TupleNodePtrNodeU32> for *const function_112 {
    #[inline(always)]
    unsafe fn apply_impl(f: Self, args: *mut TupleNodePtrNodeU32, p3: integer_sequence_2<usize>) {
        apply_impl_node_fn(f, args, p3)
    }
}

/// Apply the function to a tuple of arguments.
pub unsafe fn apply<T: Copy, U: Copy, V: Copy>(f: *const function_3<*mut T, U>, args: *mut tuple<V>) -> U
where
    *const function_3<*mut T, U>: ApplyImpl<V, U, tuple<V>>,
{
    <*const function_3<*mut T, U> as ApplyImpl<V, U, tuple<V>>>::apply_impl(f, args, rt::zeroed!(IntegerSequenceUsize))
}

pub trait Apply_2<Tuple, T>: Sized {
    unsafe fn apply(f: Self, args: *mut Tuple) -> T;
}

pub unsafe fn apply_tuple_4<T: Copy>(f: *const function_2<T>, args: tuple_5) -> T {
    apply_impl::<T>(f, args, rt::zeroed!(integer_sequence<usize>))
}

pub unsafe fn apply_isolate<T: Copy, U: Copy, V: Copy>(
    f: *const function_4<*mut Isolate, T, U>,
    args: *mut tuple_2<*mut Isolate, V>,
) -> U
where
    *const function_4<*mut Isolate, T, U>: ApplyImpl_2<V, U, tuple_2<*mut Isolate, V>>,
{
    <*const function_4<*mut Isolate, T, U> as ApplyImpl_2<V, U, tuple_2<*mut Isolate, V>>>::apply_impl(
        f,
        args,
        rt::zeroed!(IntegerSequence0<usize>),
    )
}

pub unsafe fn apply_tuple<T: Copy>(f: *const function<*const __policy_storage, T>, args: *mut tuple<T>) {
    apply_impl_tuple::<T>(f, args, rt::zeroed!(IntegerSequenceUsize));
}

pub trait Apply<Tuple>: Sized {
    unsafe fn apply(f: Self, args: *mut Tuple);
}

pub unsafe fn apply_tuple_2<T: Copy, U: Copy, V: Copy>(
    f: *const function_5<*const __policy_storage, *mut T, U>,
    args: *mut tuple_2<V, U>,
) where
    *const function_5<*const __policy_storage, *mut T, U>: ApplyImpl_3<V, U, tuple_2<V, U>>,
{
    <*const function_5<*const __policy_storage, *mut T, U> as ApplyImpl_3<V, U, tuple_2<V, U>>>::apply_impl(
        f,
        args,
        rt::zeroed!(IntegerSequence0<usize>),
    );
}

pub unsafe fn apply_tuple_3<T: Copy, U: Copy, V: Copy, W: Copy>(
    f: *const function_7<*mut T, U, V>,
    args: *mut tuple_3<W, U, V>,
) where
    *const function_7<*mut T, U, V>: ApplyImpl_4<W, U, V, tuple_3<W, U, V>>,
{
    <*const function_7<*mut T, U, V> as ApplyImpl_4<W, U, V, tuple_3<W, U, V>>>::apply_impl(
        f,
        args,
        rt::zeroed!(integer_sequence_2<usize>),
    );
}

impl<V: Copy, U: Copy, T: Copy> Apply_2<tuple<V>, U> for *const function_3<*mut T, U>
where
    Self: ApplyImpl<V, U, tuple<V>>,
{
    #[inline(always)]
    unsafe fn apply(f: Self, args: *mut tuple<V>) -> U { apply::<T, U, V>(f, args) }
}

impl<V: Copy, U: Copy, T: Copy> Apply_2<tuple_2<*mut Isolate, V>, U> for *const function_4<*mut Isolate, T, U>
where
    Self: ApplyImpl_2<V, U, tuple_2<*mut Isolate, V>>,
{
    #[inline(always)]
    unsafe fn apply(f: Self, args: *mut tuple_2<*mut Isolate, V>) -> U { apply_isolate::<T, U, V>(f, args) }
}

impl<T: Copy> Apply<tuple<T>> for *const function<*const __policy_storage, T> {
    #[inline(always)]
    unsafe fn apply(f: Self, args: *mut tuple<T>) { apply_tuple::<T>(f, args) }
}

impl<V: Copy, U: Copy, T: Copy> Apply<tuple_2<V, U>> for *const function_5<*const __policy_storage, *mut T, U>
where
    Self: ApplyImpl_3<V, U, tuple_2<V, U>>,
{
    #[inline(always)]
    unsafe fn apply(f: Self, args: *mut tuple_2<V, U>) { apply_tuple_2::<T, U, V>(f, args) }
}

impl<W: Copy, U: Copy, V: Copy, T: Copy> Apply<tuple_3<W, U, V>> for *const function_7<*mut T, U, V>
where
    Self: ApplyImpl_4<W, U, V, tuple_3<W, U, V>>,
{
    #[inline(always)]
    unsafe fn apply(f: Self, args: *mut tuple_3<W, U, V>) { apply_tuple_3::<T, U, V, W>(f, args) }
}

#[cfg(feature = "unittests")]
impl Apply<TupleNodePtrNodeNode_3> for *const function_113 {
    #[inline(always)]
    unsafe fn apply(f: Self, args: *mut TupleNodePtrNodeNode_3) { apply_node(f, args) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Function {
    pub _empty: u8,
}
