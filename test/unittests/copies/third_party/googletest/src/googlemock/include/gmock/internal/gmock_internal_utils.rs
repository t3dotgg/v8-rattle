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
use crate::include::v8_platform::Task;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{
    __policy_storage, function, function_3, function_31, function_4, function_5, function_6, function_7, function_9,
};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::tuple::{
    TupleTask, get_0, get_0_tuple, get_1, get_1_tuple, get_2, get_2_2, get_2_tuple, get_3_tuple, get_ptr_0_ptr,
    get_ptr_1, tuple, tuple_0, tuple_2, tuple_4,
};
use crate::lib::utility::{
    integer_sequence, integer_sequence_0, integer_sequence_1, integer_sequence_2, integer_sequence_4,
};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::compiler::node::Node;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::test_::unittests::copies::lib::tuple::{
    TupleEmbedderStackState, TupleFnFunctionRef, TupleGCConfig, TupleIsolateU32, get_embedder_stack_state, get_fn,
    get_gc_config, get_isolate_0, get_isolate_1,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::NativeArray;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::RelationToSourceReference;

/// This specialization is used when RawContainer is a native array type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StlContainerView {
    pub _empty: u8,
}

impl StlContainerView {
    #[inline]
    pub unsafe fn const_reference(ret: *mut NativeArray, array: *const [u32; 4]) {
        *ret = NativeArray::new(array as *const u32, 4, rt::zeroed!(RelationToSourceReference));
    }
}

pub unsafe fn apply_impl_fn(
    f: *const function_3<*mut FunctionRef<unsafe fn(usize) -> bool>>,
    args: *mut TupleFnFunctionRef,
    p3: integer_sequence_1,
) -> bool {
    <function_3<*mut FunctionRef<unsafe fn(usize) -> bool>>>::call_2(f, *get_fn(args))
}

pub unsafe fn apply_impl_isolate(
    f: *const function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>,
    args: *mut TupleIsolateU32,
    p3: integer_sequence_2<usize>,
) -> MaybeLocal<SharedArrayBuffer> {
    function_4::<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>::call_2(
        f,
        *get_isolate_0(args),
        *get_isolate_1(args),
    )
}

pub unsafe fn apply_impl_tuple(f: *const function_6, args: tuple_0, p3: integer_sequence_0<usize>) {
    function_6::call(f);
}

pub unsafe fn apply_impl_embedder_stack_state(
    f: *const function<*const __policy_storage, i32>,
    args: *mut TupleEmbedderStackState,
    p3: integer_sequence_1,
) {
    function::<*const __policy_storage, i32>::call(f, *get_embedder_stack_state(args));
}

pub unsafe fn apply_impl_gc_config(
    f: *const function<*const __policy_storage, *mut GCConfig>,
    args: *mut TupleGCConfig,
    p3: integer_sequence_1,
) {
    function::<*const __policy_storage, *mut GCConfig>::call(f, *get_gc_config(args));
}

pub unsafe fn apply_impl_task(f: *const function_31, args: *mut TupleTask, p3: integer_sequence<usize>) {
    function_31::call_task(
        f,
        unique_ptr::<Task, default_delete<Task>>::new_move(get_0::<
            unique_ptr<Task, default_delete<Task>>,
            f64,
            *const SourceLocation,
        >(args)),
        *get_1::<unique_ptr<Task, default_delete<Task>>, f64, *const SourceLocation>(args),
        get_2_2::<unique_ptr<Task, default_delete<Task>>, f64, *const SourceLocation>(args),
    );
}

pub unsafe fn apply_impl_node_2(
    f: *const function_5<*const __policy_storage, *mut Node, *mut Node>,
    args: *mut tuple_2<*mut Node, *mut Node>,
    p3: integer_sequence_2<usize>,
) {
    function_5::<*const __policy_storage, *mut Node, *mut Node>::call_2(
        f,
        *get_ptr_0_ptr::<Node, Node>(args),
        *get_ptr_1::<Node, Node>(args),
    );
}

pub unsafe fn apply_impl_node_3(
    f: *const function_7<*mut Node, *mut Node, u32>,
    args: *mut tuple<*mut Node, *mut Node, u32>,
    p3: integer_sequence<usize>,
) {
    function_7::<*mut Node, *mut Node, u32>::call(
        f,
        *get_0::<*mut Node, *mut Node, u32>(args),
        *get_1::<*mut Node, *mut Node, u32>(args),
        *get_2::<*mut Node, *mut Node, u32>(args),
    );
}

pub unsafe fn apply_impl_node_4(
    f: *const function_9<*mut Node, *mut Node, *mut Node, *mut Node>,
    args: *mut tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
    p3: integer_sequence_4<usize>,
) {
    function_9::<*mut Node, *mut Node, *mut Node, *mut Node>::call(
        f,
        *get_0_tuple::<*mut Node, *mut Node, *mut Node, *mut Node>(args),
        *get_1_tuple::<*mut Node, *mut Node, *mut Node, *mut Node>(args),
        *get_2_tuple::<*mut Node, *mut Node, *mut Node, *mut Node>(args),
        *get_3_tuple::<*mut Node, *mut Node, *mut Node, *mut Node>(args),
    );
}

/// Apply the function to a tuple of arguments.
pub unsafe fn apply_tuple(f: *const function_6, args: tuple_0) {
    apply_impl_tuple(f, args, rt::zeroed!(integer_sequence_0<usize>));
}

pub unsafe fn apply_embedder_stack_state(
    f: *const function<*const __policy_storage, i32>,
    args: *mut TupleEmbedderStackState,
) {
    apply_impl_embedder_stack_state(f, args, rt::zeroed!(integer_sequence_1));
}

pub unsafe fn apply_gc_config(f: *const function<*const __policy_storage, *mut GCConfig>, args: *mut TupleGCConfig) {
    apply_impl_gc_config(f, args, rt::zeroed!(integer_sequence_1));
}

pub unsafe fn apply_node(
    f: *const function_9<*mut Node, *mut Node, *mut Node, *mut Node>,
    args: *mut tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
) {
    apply_impl_node_4(f, args, rt::zeroed!(integer_sequence_4<usize>));
}
