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
use crate::include::v8_local_handle::MaybeLocal;
use crate::lib::functional::{
    __policy_storage, function, function_2, function_3, function_31, function_4, function_5, function_6, function_7,
    function_9,
};
use crate::lib::memory::unique_ptr;
use crate::lib::tuple::{
    TupleTask, get_0, get_0_tuple, get_1, get_1_tuple, get_2, get_2_2, get_2_tuple, get_3_tuple, get_ptr_0, get_ptr_1,
    get_ptr_tuple, tuple, tuple_0, tuple_1, tuple_1_3, tuple_2, tuple_4,
};
use crate::lib::utility::{
    integer_sequence, integer_sequence_1, integer_sequence_2, integer_sequence_3, integer_sequence_4,
};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::compiler::node::Node;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::test_::unittests::copies::lib::tuple::{
    TupleEmbedderStackState, TupleF64, TupleFnFunctionRef, TupleGCConfig, TupleIsolateU32, get_embedder_stack_state,
    get_f64, get_fn, get_gc_config, get_isolate_0, get_isolate_1, get_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::NativeArray;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::RelationToSourceReference;
use rt::{Place as _, Ptr, Text as _};

/// This specialization is used when RawContainer is a native array type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StlContainerView {
    pub _empty: u8,
}

impl StlContainerView {
    #[inline]
    pub unsafe fn const_reference(ret: Ptr<NativeArray>, array: Ptr<[u32; 4]>) {
        *ret.m() = NativeArray::new(array.cast(), 4, rt::zeroed!(RelationToSourceReference));
    }
}

pub unsafe fn apply_impl_fn(
    f: Ptr<function_2<*mut FunctionRef<unsafe fn(usize) -> bool>>>,
    args: Ptr<TupleFnFunctionRef>,
    p3: integer_sequence_1,
) -> bool {
    f.call(*get_fn(args))
}

pub unsafe fn apply_impl_tuple(f: Ptr<function_3<*const i8>>, args: tuple_0, p3: integer_sequence<usize>) -> Ptr<i8> {
    f.call_fn()
}

pub unsafe fn apply_impl_isolate(
    f: Ptr<function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>>,
    args: Ptr<TupleIsolateU32>,
    p3: integer_sequence_2<usize>,
) -> MaybeLocal<SharedArrayBuffer> {
    f.call_isolate(*get_isolate_0(args), *get_isolate_1(args))
}

pub unsafe fn apply_impl_tuple_2(f: Ptr<function_6>, args: tuple_0, p3: integer_sequence<usize>) { f.call(); }

pub unsafe fn apply_impl_embedder_stack_state(
    f: Ptr<function<*const __policy_storage, i32>>,
    args: Ptr<TupleEmbedderStackState>,
    p3: integer_sequence_1,
) {
    f.call(*get_embedder_stack_state(args));
}

pub unsafe fn apply_impl_gc_config(
    f: Ptr<function<*const __policy_storage, *mut GCConfig>>,
    args: Ptr<TupleGCConfig>,
    p3: integer_sequence_1,
) {
    f.call_2(*get_gc_config(args));
}

pub unsafe fn apply_impl_f64(
    f: Ptr<function<*const __policy_storage, f64>>,
    args: Ptr<TupleF64>,
    p3: integer_sequence_1,
) {
    f.call(*get_f64(args));
}

pub unsafe fn apply_impl_task(f: Ptr<function_31>, args: Ptr<TupleTask>, p3: integer_sequence_3<usize>) {
    f.call_task(unique_ptr::new_move(get_0(args)), *get_1(args), get_2_2(args));
}

pub unsafe fn apply_impl_usize(
    f: Ptr<function<*const __policy_storage, usize>>,
    args: Ptr<tuple_1_3>,
    p3: integer_sequence_1,
) {
    f.call(*get_usize(args));
}

pub unsafe fn apply_impl_node_0(
    f: Ptr<function<*const __policy_storage, *mut Node>>,
    args: Ptr<tuple_1<Ptr<Node>>>,
    p3: integer_sequence_1,
) {
    f.call(*get_ptr_tuple(args));
}

pub unsafe fn apply_impl_node_2(
    f: Ptr<function_5<*const __policy_storage, *mut Node, *mut Node>>,
    args: Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>,
    p3: integer_sequence_2<usize>,
) {
    f.call(*get_ptr_0(args), *get_ptr_1(args));
}

pub unsafe fn apply_impl_node_3(
    f: Ptr<function_7<*mut Node, *mut Node, u32>>,
    args: Ptr<tuple<Ptr<Node>, Ptr<Node>, u32>>,
    p3: integer_sequence_3<usize>,
) {
    f.call_node(*get_0(args), *get_1(args), *get_2(args));
}

pub unsafe fn apply_impl_node_4(
    f: Ptr<function_9<*mut Node, *mut Node, *mut Node, *mut Node>>,
    args: Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>,
    p3: integer_sequence_4<usize>,
) {
    f.call(*get_0_tuple(args), *get_1_tuple(args), *get_2_tuple(args), *get_3_tuple(args));
}

/// Apply the function to a tuple of arguments.
pub unsafe fn apply_tuple(f: Ptr<function_3<*const i8>>, args: tuple_0) -> Ptr<i8> {
    apply_impl_tuple(f, args, rt::zeroed!(integer_sequence<usize>))
}

pub unsafe fn apply_tuple_2(f: Ptr<function_6>, args: tuple_0) {
    apply_impl_tuple_2(f, args, rt::zeroed!(integer_sequence<usize>));
}

pub unsafe fn apply_node(
    f: Ptr<function_9<*mut Node, *mut Node, *mut Node, *mut Node>>,
    args: Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>,
) {
    apply_impl_node_4(f, args, rt::zeroed!(integer_sequence_4<usize>));
}
