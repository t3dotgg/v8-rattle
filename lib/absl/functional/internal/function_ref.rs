// Copyright 2019 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/functional/internal/function_ref.h

use crate::lib::absl::strings::cord::Cord;
use crate::lib::functional::{
    invoke, invoke_4, invoke_5, invoke_8, invoke_move, invoke_ref, invoke_string_view_run_command_closure,
};
use crate::lib::string_view::string_view;
use crate::lib::type_traits::{CallWithArgs, CallWithIndex, CallWithMin, CallWithSeed, CallWithTest, Call_2, Call_4};
use crate::src::baseline::baseline_compiler;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::HashKey;
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::ctrl_t;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::AssertHashEqConsistentImplClosure;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::StatusRepToStringClosure;
use crate::third_party::abseil_cpp::absl::status::status_builder::SetCodeClosure;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTest;
#[cfg(feature = "v8")]
use crate::lib::functional::{
    invoke_7, invoke_execute_main_thread_while_parked_closure, invoke_execute_while_parked_closure,
    invoke_js_function_ref, invoke_value_node,
};
#[cfg(feature = "v8")]
use crate::lib::type_traits::CallWithTarget;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::JSFunctionRef;
#[cfg(feature = "v8")]
use crate::src::heap::local_heap::{Call, ExecuteMainThreadWhileParkedClosure, ExecuteWhileParkedClosure};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{Node, SmiConstant, ValueNode};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::ReduceResult;
#[cfg(feature = "v8")]
use crate::src::objects::backing_store;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::type_traits::CallWithAlt;

/// Like a void* that can handle function pointers as well. The standard does not
/// allow function pointers to round-trip through void*, but void(*)() is fine.
///
/// Note: It's important that this class remains trivial and is the same size as
/// a pointer, since this allows the compiler to perform tail-call optimizations
/// when the underlying function is a callable object with a matching signature.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VoidPtr {
    pub obj: *const rt::c_void,
}

impl VoidPtr {
    #[inline(always)]
    pub unsafe fn fun(&self) -> *mut Option<unsafe extern "C" fn()> {
        &raw const self.obj as *mut Option<unsafe extern "C" fn()>
    }
}

///
/// invoke_object and invoke_function provide static "Invoke" functions that can be
/// used as Invokers for objects or functions respectively.
///
/// static_cast<R> handles the case the return type is void.
pub unsafe fn invoke_object_ref_2<T: Copy>(ptr: VoidPtr)
where
    T: Call_2,
{
    invoke_8::<T>(ptr.obj as *mut T);
}

pub unsafe fn invoke_object_ref<T: Copy>(ptr: VoidPtr)
where
    T: Call_4,
{
    invoke_ref::<T>(ptr.obj as *mut T);
}

#[cfg(feature = "v8")]
pub unsafe fn invoke_object_execute_while_parked_closure<T: Copy>(ptr: VoidPtr)
where
    T: Call,
{
    invoke_execute_while_parked_closure::<T>(ptr.obj as *mut ExecuteWhileParkedClosure<T>);
}

#[cfg(feature = "v8")]
pub unsafe fn invoke_object_execute_main_thread_while_parked_closure<T: Copy>(ptr: VoidPtr)
where
    T: Call,
{
    invoke_execute_main_thread_while_parked_closure::<T>(ptr.obj as *mut ExecuteMainThreadWhileParkedClosure<T>);
}

pub unsafe fn invoke_object_void_ptr_ref<Args0: Copy, Args1: Copy, T: Copy>(ptr: VoidPtr, args: Args0, args_2: Args1)
where
    T: baseline_compiler::Call<Args0, Args1>,
{
    invoke_move::<*mut T, Args0, Args1>(ptr.obj as *mut T, args, args_2);
}

pub unsafe fn invoke_object_plain_to_string_closure(p0: usize, p1: string_view, p2: *const Cord) {
    invoke_object_void_ptr_ref::<string_view, *const Cord, StatusRepToStringClosure>(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn invoke_object_plain_set_code_closure(p0: usize, p1: string_view, p2: *const Cord) {
    invoke_object_void_ptr_ref::<string_view, *const Cord, SetCodeClosure>(rt::same_bytes(p0), p1, p2)
}

#[cfg(feature = "unittests")]
pub unsafe fn invoke_object_fuzz_test<T: Copy>(ptr: VoidPtr, args: *mut FuzzTest)
where
    T: CallWithAlt<*mut FuzzTest, FuzzTest, 0, (), 0, 0>,
{
    invoke::<T, *mut FuzzTest, FuzzTest>(ptr.obj as *mut T, args);
}

pub unsafe fn invoke_object_2<Args0: Copy, Args1: Copy, T: Copy, U: Copy, Args2: Copy>(
    ptr: VoidPtr,
    args: Args0,
    args_2: Args1,
    args_3: T,
) where
    *mut U: Invoke<Args0, Args1, T, Args2>,
{
    <*mut U as Invoke<Args0, Args1, T, Args2>>::invoke(ptr.obj as *mut U, args, args_2, args_3);
}

pub unsafe fn invoke_object_string_view<T: Copy>(ptr: VoidPtr, args: string_view)
where
    T: CallWithArgs<string_view, ()>,
{
    invoke_string_view_run_command_closure::<T>(ptr.obj as *mut T, args);
}

pub unsafe fn invoke_object_usize<T: Copy, U: Copy, const N: bool, const M: usize, V: Copy>(
    ptr: VoidPtr,
    args: usize,
) -> usize
where
    HashKey<T, U, N, M, V>: CallWithSeed<usize, usize, 0, 0>,
{
    invoke_4::<*mut HashKey<T, U, N, M, V>, usize, usize, *mut HashKey<T, U, N, M, V>, 0>(
        ptr.obj as *mut HashKey<T, U, N, M, V>,
        args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn invoke_object<R: Copy, T: Copy>(ptr: VoidPtr) -> R
where
    T: backing_store::Call<*const T, R>,
{
    invoke_7::<T, R>(ptr.obj as *const T)
}

pub unsafe fn invoke_object_void_ptr_void<Args0: Copy, Args1: Copy, T: Copy>(ptr: VoidPtr, args: Args0, args_2: Args1)
where
    T: CallWithIndex<Args0, Args1>,
{
    invoke_move::<*const T, Args0, Args1>(ptr.obj as *const T, args, args_2);
}

#[cfg(feature = "v8")]
pub unsafe fn invoke_object_bool<T: Copy>(ptr: VoidPtr) -> bool
where
    T: backing_store::Call<*const T, *mut rt::c_void>,
{
    !invoke_7::<T, *mut rt::c_void>(ptr.obj as *const T).is_null()
}

pub unsafe fn invoke_object_3<Args0: Copy, R: Copy, T: Copy>(ptr: VoidPtr, args: Args0) -> R
where
    T: CallWithTest<*const T, Args0, R, (), (), (), (), (), (), (), (), (), ()>,
{
    invoke_5::<T, Args0, R, (), (), (), (), (), (), (), (), (), ()>(ptr.obj as *const T, args)
}

#[cfg(feature = "v8")]
pub unsafe fn invoke_object_build_virtual_arguments_object_closure<const N: u8>(ptr: VoidPtr) -> ReduceResult {
    ReduceResult::new(
        &raw mut (*invoke_7::<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<N>, *mut SmiConstant>(
            ptr.obj as *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<N>,
        ))
        .base
        .base
        .base
        .base
        .base,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn invoke_object_reduce_result<T: Copy, U: Copy>(ptr: VoidPtr) -> ReduceResult
where
    T: backing_store::Call<*const T, *mut U>,
{
    ReduceResult::new(invoke_7::<T, *mut U>(ptr.obj as *const T) as *mut Node)
}

#[cfg(feature = "v8")]
pub unsafe fn invoke_object_value_node<R: Copy, T: Copy>(
    ret: *mut R,
    ptr: VoidPtr,
    args: JSFunctionRef,
    args_2: *mut ValueNode,
    args_3: *mut ValueNode,
    args_4: *mut ValueNode,
    args_5: *mut ValueNode,
    args_6: *mut ValueNode,
    args_7: *mut ValueNode,
) where
    T: CallWithTarget<R>,
{
    invoke_js_function_ref::<R, T>(ret, ptr.obj as *const T, args, args_2, args_3, args_4, args_5, args_6, args_7);
}

#[cfg(feature = "v8")]
pub unsafe fn invoke_object_void_ptr_reduce_result<T: Copy>(
    ptr: VoidPtr,
    args: *mut ValueNode,
    args_2: *mut ValueNode,
) -> ReduceResult
where
    T: CallWithMin<*const T, *mut ValueNode, ReduceResult>,
{
    invoke_value_node::<T>(ptr.obj as *const T, args, args_2)
}

pub unsafe fn invoke_object_plain_assert_hash_eq_consistent_impl_closure(
    p0: usize,
    p1: *const ctrl_t,
    p2: *mut rt::c_void,
) {
    invoke_object_void_ptr_void::<*const ctrl_t, *mut rt::c_void, AssertHashEqConsistentImplClosure>(
        rt::same_bytes(p0),
        p1,
        p2,
    )
}

pub trait Invoke<_Args0, _Args1, T, _Args2>: Sized {
    unsafe fn invoke(__f: Self, __args: _Args0, __args_2: _Args1, __args_3: T);
}
