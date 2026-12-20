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

use crate::lib::absl::functional::internal::function_ref::{
    VoidPtr, invoke_object_execute_main_thread_while_parked_closure, invoke_object_ref_void_ptr,
};
use crate::src::d8::copies::lib::functional::invoke;
use crate::src::d8::d8::{
    JoinAllWorkerAndIsolateThreadsClosure, MainClosure, QuitOnceClosure, WaitForAllWorkerAndIsolateThreadsClosure,
    WorkerTerminateAndWaitClosure,
};
use crate::src::heap::local_heap::ExecuteMainThreadWhileParkedClosure;

pub unsafe fn invoke_object_plain(p0: usize) { invoke_object(rt::same_bytes(p0)) }

pub unsafe fn invoke_object_plain_2(p0: usize) {
    invoke_object_ref_void_ptr::<ExecuteMainThreadWhileParkedClosure<MainClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_5(p0: usize) {
    invoke_object_execute_main_thread_while_parked_closure::<QuitOnceClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_4(p0: usize) {
    invoke_object_execute_main_thread_while_parked_closure::<JoinAllWorkerAndIsolateThreadsClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_3(p0: usize) {
    invoke_object_execute_main_thread_while_parked_closure::<WaitForAllWorkerAndIsolateThreadsClosure>(rt::same_bytes(
        p0,
    ))
}

///
/// invoke_object and invoke_function provide static "Invoke" functions that can be
/// used as Invokers for objects or functions respectively.
///
/// static_cast<R> handles the case the return type is void.
pub unsafe fn invoke_object(ptr: VoidPtr) {
    invoke(ptr.obj as *mut ExecuteMainThreadWhileParkedClosure<WorkerTerminateAndWaitClosure>);
}
