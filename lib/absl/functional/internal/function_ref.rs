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

use crate::lib::algorithm::InvokeHashEqHash;
use crate::lib::functional::{
    Invoke, InvokeExecuteMainThreadWhileParkedClosure, InvokeGetBufferSizeAndAlignmentForClosure,
    InvokePrintCorpusValueClosure, invoke, invoke_5, invoke_6, invoke_move, invoke_ref,
};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTest;
#[cfg(feature = "v8")]
use crate::lib::functional::{InvokeTryReduceArrayForEachClosure, invoke_js_function_ref};
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::JSFunctionRef;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::ValueNode;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::ReduceResult;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{InvokeHandleReplacementFieldClosure, invoke_3};

/// Like a void* that can handle function pointers as well. The standard does not
/// allow function pointers to round-trip through void*, but void(*)() is fine.
///
/// Note: It's important that this class remains trivial and is the same size as
/// a pointer, since this allows the compiler to perform tail-call optimizations
/// when the underlying function is a callable object with a matching signature.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VoidPtr {
    pub obj: Ptr<rt::c_void>,
}

impl VoidPtr {
    #[inline(always)]
    pub unsafe fn fun(&self) -> Ptr<Option<unsafe extern "C" fn()>> {
        Ptr::new(&raw const self.obj as *mut Option<unsafe extern "C" fn()>)
    }
}

///
/// invoke_object and invoke_function provide static "Invoke" functions that can be
/// used as Invokers for objects or functions respectively.
///
/// static_cast<R> handles the case the return type is void.
pub unsafe fn invoke_object_void_void_ptr<T: Copy>(ptr: VoidPtr)
where
    Ptr<T>: InvokeExecuteMainThreadWhileParkedClosure<Ptr<T>>,
{
    invoke_6::<Ptr<T>, T>(ptr.obj.cast());
}

pub unsafe fn invoke_object_with_2_args<Args0: Copy, Args1: Copy, T: Copy>(ptr: VoidPtr, args: Args0, args_2: Args1)
where
    Ptr<T>: InvokeGetBufferSizeAndAlignmentForClosure<Args0, Args1>,
{
    invoke_move::<_, Args1, T>(ptr.obj.cast(), args, args_2);
}

#[cfg(feature = "unittests")]
pub unsafe fn invoke_object_void_fuzz_test<T: Copy>(ptr: VoidPtr, args: Ptr<FuzzTest>)
where
    Ptr<T>: InvokeHandleReplacementFieldClosure<Ptr<FuzzTest>, Ptr<T>, Ptr<FuzzTest>, ()>,
{
    invoke_3::<Ptr<T>, Ptr<FuzzTest>, T, _>(ptr.obj.cast(), args);
}

pub unsafe fn invoke_object_with_3_args<Args0: Copy, Args1: Copy, Args2: Copy, T: Copy, U: Copy>(
    ptr: VoidPtr,
    args: Args0,
    args_2: Args1,
    args_3: T,
) where
    Ptr<U>: InvokePrintCorpusValueClosure<Args0, Args1, T, Args2>,
{
    invoke_ref::<_, _, Args2, U, _>(ptr.obj.cast(), args, args_2, args_3);
}

pub unsafe fn invoke_object_with_arg<R: Copy, Args0: Copy, T: Copy>(ptr: VoidPtr, args: Args0) -> R
where
    Ptr<T>: InvokeHashEqHash<Args0, R, Ptr<T>, Args0, (), (), (), (), (), (), (), (), (), (), (), ()>,
{
    invoke::<Ptr<T>, Args0, Ptr<T>, _, _, (), (), (), (), (), (), (), (), (), (), (), ()>(ptr.obj.cast(), args)
}

pub unsafe fn invoke_object_bool<T: Copy>(ptr: VoidPtr) -> bool
where
    Ptr<T>: Invoke<Ptr<rt::c_void>>,
{
    !invoke_5::<T, Ptr<rt::c_void>>(ptr.obj.cast()).is_null()
}

pub unsafe fn invoke_object<R: Copy, T: Copy>(ptr: VoidPtr) -> R
where
    Ptr<T>: Invoke<R>,
{
    invoke_5::<T, _>(ptr.obj.cast())
}

#[cfg(feature = "v8")]
pub unsafe fn invoke_object_reduce_result_build_virtual_arguments_object_closure<const N: u8>(
    ptr: VoidPtr,
) -> ReduceResult {
    ReduceResult::new(
        invoke_5::<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<N>, _>(ptr.obj.cast())
            .base
            .base
            .base
            .base
            .base
            .p(),
    )
}

#[cfg(feature = "v8")]
pub unsafe fn invoke_object_reduce_result<T: Copy, U: Copy>(ptr: VoidPtr) -> ReduceResult
where
    Ptr<T>: Invoke<Ptr<U>>,
{
    ReduceResult::new(invoke_5::<T, Ptr<U>>(ptr.obj.cast()).cast())
}

#[cfg(feature = "v8")]
pub unsafe fn invoke_object_js_function_ref<R: Copy, T: Copy>(
    ret: Ptr<R>,
    ptr: VoidPtr,
    args: JSFunctionRef,
    args_2: Ptr<ValueNode>,
    args_3: Ptr<ValueNode>,
    args_4: Ptr<ValueNode>,
    args_5: Ptr<ValueNode>,
    args_6: Ptr<ValueNode>,
    args_7: Ptr<ValueNode>,
) where
    Ptr<R>: InvokeTryReduceArrayForEachClosure<T, Ptr<T>>,
{
    invoke_js_function_ref::<_, T>(ret, ptr.obj.cast(), args, args_2, args_3, args_4, args_5, args_6, args_7);
}
