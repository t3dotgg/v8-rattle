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

use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{
    __policy_storage, function, function_111, function_112, function_113, function_15, function_44, function_6,
    function_78,
};
use crate::lib::memory::UniquePtrTask;
use crate::lib::tuple::{
    TupleF64Task, TupleFn, TupleNodePtrNodeNode_3, TupleNodePtrNodeU32, get_move, get_move_0_3,
    get_move_0_tuple_move_2, get_move_0_tuple_move_3, get_move_1_3, get_move_1_4, get_move_1_tuple_move_2,
    get_move_2_2, get_move_2_3, get_move_2_tuple_move_2, get_move_3_tuple_move_2, tuple, tuple_2, tuple_5,
};
use crate::lib::utility::{
    IntegerSequence0, IntegerSequence0_2, IntegerSequenceUsize, integer_sequence, integer_sequence_2,
};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::compiler::node::Node;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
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

pub unsafe fn apply_impl_fn(f: *const function_15, args: *mut TupleFn, p3: IntegerSequenceUsize) -> bool {
    function_15::call_2(f, *get_move_0_tuple_move_3::<FunctionRef<unsafe fn(usize) -> bool>>(args))
}

pub unsafe fn apply_impl_isolate(
    f: *const function_44,
    args: *mut tuple_2<*mut Isolate, u32>,
    p3: IntegerSequence0<usize>,
) -> MaybeLocal<SharedArrayBuffer> {
    function_44::call_2(f, *get_move::<*mut Isolate, u32>(args), *get_move_1_3::<*mut Isolate, u32>(args))
}

pub unsafe fn apply_impl_tuple(f: *const function_6, args: tuple_5, p3: integer_sequence<usize>) {
    function_6::call(f);
}

pub unsafe fn apply_impl_embedder_stack_state(
    f: *const function<*const __policy_storage, i32>,
    args: *mut tuple<EmbedderStackState>,
    p3: IntegerSequenceUsize,
) {
    function::<*const __policy_storage, i32>::call_embedder_stack_state(
        f,
        *get_move_0_tuple_move_3::<EmbedderStackState>(args),
    );
}

pub unsafe fn apply_impl_gc_config(
    f: *const function<*const __policy_storage, *mut GCConfig>,
    args: *mut tuple<GCConfig>,
    p3: IntegerSequenceUsize,
) {
    function::<*const __policy_storage, *mut GCConfig>::call(f, *get_move_0_tuple_move_3::<GCConfig>(args));
}

pub unsafe fn apply_impl_task(f: *const function_78, args: *mut TupleF64Task, p3: integer_sequence_2<usize>) {
    function_78::call_task(
        f,
        UniquePtrTask::new_move(get_move_0_3::<UniquePtrTask, f64, *const SourceLocation>(args)),
        *get_move_1_4::<UniquePtrTask, f64, *const SourceLocation>(args),
        get_move_2_2::<UniquePtrTask, f64, *const SourceLocation>(args),
    );
}

pub unsafe fn apply_impl_node_node(
    f: *const function_111,
    args: *mut tuple_2<*mut Node, *mut Node>,
    p3: IntegerSequence0<usize>,
) {
    function_111::call_3(f, *get_move::<*mut Node, *mut Node>(args), *get_move_1_3::<*mut Node, *mut Node>(args));
}

pub unsafe fn apply_impl_node_fn(
    f: *const function_112,
    args: *mut TupleNodePtrNodeU32,
    p3: integer_sequence_2<usize>,
) {
    function_112::call(
        f,
        *get_move_0_3::<*mut Node, *mut Node, u32>(args),
        *get_move_1_4::<*mut Node, *mut Node, u32>(args),
        *get_move_2_3::<*mut Node, *mut Node, u32>(args),
    );
}

pub unsafe fn apply_impl_node_3(
    f: *const function_113,
    args: *mut TupleNodePtrNodeNode_3,
    p3: IntegerSequence0_2<usize>,
) {
    function_113::call(
        f,
        *get_move_0_tuple_move_2::<*mut Node, *mut Node, *mut Node, *mut Node>(args),
        *get_move_1_tuple_move_2::<*mut Node, *mut Node, *mut Node, *mut Node>(args),
        *get_move_2_tuple_move_2::<*mut Node, *mut Node, *mut Node, *mut Node>(args),
        *get_move_3_tuple_move_2::<*mut Node, *mut Node, *mut Node, *mut Node>(args),
    );
}

/// Apply the function to a tuple of arguments.
pub unsafe fn apply_tuple(f: *const function_6, args: tuple_5) {
    apply_impl_tuple(f, args, rt::zeroed!(integer_sequence<usize>));
}

pub unsafe fn apply_embedder_stack_state(
    f: *const function<*const __policy_storage, i32>,
    args: *mut tuple<EmbedderStackState>,
) {
    apply_impl_embedder_stack_state(f, args, rt::zeroed!(IntegerSequenceUsize));
}

pub unsafe fn apply_gc_config(f: *const function<*const __policy_storage, *mut GCConfig>, args: *mut tuple<GCConfig>) {
    apply_impl_gc_config(f, args, rt::zeroed!(IntegerSequenceUsize));
}

pub unsafe fn apply_node(f: *const function_113, args: *mut TupleNodePtrNodeNode_3) {
    apply_impl_node_3(f, args, rt::zeroed!(IntegerSequence0_2<usize>));
}
