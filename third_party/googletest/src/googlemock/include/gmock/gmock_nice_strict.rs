// Copyright 2008, Google Inc.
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
// From third_party/googletest/src/googlemock/include/gmock/gmock-nice-strict.h

use crate::lib::memory::Delete;
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::compiler::graph_reducer::{Reducer, Reduction};
use crate::src::compiler::node::Node;
use crate::test_::unittests::compiler::graph_reducer_unittest::{MockAdvancedReducerEditor, MockReducer};
use crate::test_::unittests::libplatform::default_platform_unittest;
use crate::test_::unittests::libplatform::default_platform_unittest::{MockIdleTask, TestBackgroundTask};
use crate::test_::unittests::libplatform::worker_thread_unittest::MockTask;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::Mock;

// We need to mark these classes with this declspec to ensure that
// the empty base class optimization is performed.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NiceMockImpl {
    pub _empty: u8,
}

impl NiceMockImpl {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { Mock::allow_uninteresting_calls(this as usize); }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mock::unregister_call_reaction(this as usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictMockImpl<Base> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Base>,
}

impl<Base: Copy> StrictMockImpl<Base> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { Mock::fail_uninteresting_calls(this as usize); }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mock::unregister_call_reaction(this as usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NiceMock {
    pub base: MockAdvancedReducerEditor,
}

impl NiceMock {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MockAdvancedReducerEditor::destroy(this as *mut MockAdvancedReducerEditor);
        NiceMockImpl::destroy(this as *mut NiceMockImpl);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NiceMockImpl::construct(this as *mut NiceMockImpl);
        *(this as *mut MockAdvancedReducerEditor) = rt::zeroed!(MockAdvancedReducerEditor);
        MockAdvancedReducerEditor::construct(this as *mut MockAdvancedReducerEditor);
        (*this).base.base.vptr = rt::table!(NICE_MOCK_VTABLE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NiceMockVtable {
    pub destroy: unsafe fn(*mut NiceMock),
    pub delete: unsafe fn(*mut NiceMock),
    pub replace: unsafe fn(*mut NiceMock, *mut Node, *mut Node),
    pub replace_2: unsafe fn(*mut NiceMock, *mut Node, *mut Node, u32),
    pub revisit: unsafe fn(*mut NiceMock, *mut Node),
    pub replace_with_value: unsafe fn(*mut NiceMock, *mut Node, *mut Node, *mut Node, *mut Node),
}

pub static NICE_MOCK_VTABLE: rt::Const<(rt::VTable<NiceMockVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NiceMockVtable {
        destroy: NiceMock::destroy,
        delete: |p0| unsafe {
            NiceMock::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        replace: |p0, p1, p2| unsafe {
            MockAdvancedReducerEditor::replace(p0 as *mut MockAdvancedReducerEditor, p1, p2)
        },
        replace_2: |p0, p1, p2, p3| unsafe {
            MockAdvancedReducerEditor::replace_with_gmock_a2(p0 as *mut MockAdvancedReducerEditor, p1, p2, p3)
        },
        revisit: |p0, p1| unsafe { MockAdvancedReducerEditor::revisit(p0 as *mut MockAdvancedReducerEditor, p1) },
        replace_with_value: |p0, p1, p2, p3, p4| unsafe {
            MockAdvancedReducerEditor::replace_with_value(p0 as *mut MockAdvancedReducerEditor, p1, p2, p3, p4)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictMock<MockClass> {
    pub base: MockClass,
}

impl StrictMock<MockAdvancedReducerEditor> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MockAdvancedReducerEditor::destroy(this as *mut MockAdvancedReducerEditor);
        StrictMockImpl::<MockAdvancedReducerEditor>::destroy(this as *mut StrictMockImpl<MockAdvancedReducerEditor>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StrictMockImpl::<MockAdvancedReducerEditor>::construct(this as *mut StrictMockImpl<MockAdvancedReducerEditor>);
        *(this as *mut MockAdvancedReducerEditor) = rt::zeroed!(MockAdvancedReducerEditor);
        MockAdvancedReducerEditor::construct(this as *mut MockAdvancedReducerEditor);
        (*this).base.base.vptr = rt::table!(STRICT_MOCK_MOCK_ADVANCED_REDUCER_EDITOR_VTABLE);
    }
}

impl StrictMock<MockReducer> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MockReducer::destroy(this as *mut MockReducer);
        StrictMockImpl::<MockReducer>::destroy(this as *mut StrictMockImpl<MockReducer>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StrictMockImpl::<MockReducer>::construct(this as *mut StrictMockImpl<MockReducer>);
        *(this as *mut MockReducer) = rt::zeroed!(MockReducer);
        MockReducer::construct(this as *mut MockReducer);
        (*this).base.base.vptr = rt::table!(STRICT_MOCK_MOCK_REDUCER_VTABLE);
    }
}

impl StrictMock<MockTask> {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const StrictMockVtable<MockTask>)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MockTask::destroy(this as *mut MockTask);
        StrictMockImpl::<MockTask>::destroy(this as *mut StrictMockImpl<MockTask>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StrictMockImpl::<MockTask>::construct(this as *mut StrictMockImpl<MockTask>);
        *(this as *mut MockTask) = rt::zeroed!(MockTask);
        MockTask::construct(this as *mut MockTask);
        (*this).base.base.vptr = rt::table!(STRICT_MOCK_MOCK_TASK_VTABLE);
    }
}

impl StrictMock<MockIdleTask> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MockIdleTask::destroy(this as *mut MockIdleTask);
        StrictMockImpl::<MockIdleTask>::destroy(this as *mut StrictMockImpl<MockIdleTask>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StrictMockImpl::<MockIdleTask>::construct(this as *mut StrictMockImpl<MockIdleTask>);
        *(this as *mut MockIdleTask) = rt::zeroed!(MockIdleTask);
        MockIdleTask::construct(this as *mut MockIdleTask);
        (*this).base.base.vptr = rt::table!(STRICT_MOCK_MOCK_IDLE_TASK_VTABLE);
    }
}

impl StrictMock<default_platform_unittest::MockTask> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        default_platform_unittest::MockTask::destroy(this as *mut default_platform_unittest::MockTask);
        StrictMockImpl::<default_platform_unittest::MockTask>::destroy(
            this as *mut StrictMockImpl<default_platform_unittest::MockTask>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StrictMockImpl::<default_platform_unittest::MockTask>::construct(
            this as *mut StrictMockImpl<default_platform_unittest::MockTask>,
        );
        *(this as *mut default_platform_unittest::MockTask) = rt::zeroed!(default_platform_unittest::MockTask);
        default_platform_unittest::MockTask::construct(this as *mut default_platform_unittest::MockTask);
        (*this).base.base.vptr = rt::table!(STRICT_MOCK_MOCK_TASK_2_VTABLE);
    }
}

impl StrictMock<TestBackgroundTask> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestBackgroundTask::destroy(this as *mut TestBackgroundTask);
        StrictMockImpl::<TestBackgroundTask>::destroy(this as *mut StrictMockImpl<TestBackgroundTask>);
    }

    #[inline]
    pub unsafe fn construct_with_arg1(this: *mut Self, arg1: *mut *mut Semaphore, arg2: *mut *mut bool) {
        StrictMockImpl::<TestBackgroundTask>::construct(this as *mut StrictMockImpl<TestBackgroundTask>);
        TestBackgroundTask::construct(this as *mut TestBackgroundTask, *arg1, *arg2);
        (*this).base.base.vptr = rt::table!(STRICT_MOCK_TEST_BACKGROUND_TASK_VTABLE);
    }
}

rt::forward!(StrictMock<MockTask> as Delete<(), (), ()>: delete(this: *mut Self) = StrictMock::<MockTask>::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictMockVtable_2 {
    pub destroy: unsafe fn(*mut StrictMock<MockAdvancedReducerEditor>),
    pub delete: unsafe fn(*mut StrictMock<MockAdvancedReducerEditor>),
    pub replace: unsafe fn(*mut StrictMock<MockAdvancedReducerEditor>, *mut Node, *mut Node),
    pub replace_2: unsafe fn(*mut StrictMock<MockAdvancedReducerEditor>, *mut Node, *mut Node, u32),
    pub revisit: unsafe fn(*mut StrictMock<MockAdvancedReducerEditor>, *mut Node),
    pub replace_with_value:
        unsafe fn(*mut StrictMock<MockAdvancedReducerEditor>, *mut Node, *mut Node, *mut Node, *mut Node),
}

impl rt::Destroy for StrictMock<MockAdvancedReducerEditor> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictMock<MockAdvancedReducerEditor>) {
        StrictMock::<MockAdvancedReducerEditor>::destroy(this)
    }
}

pub static STRICT_MOCK_MOCK_ADVANCED_REDUCER_EDITOR_VTABLE: rt::Const<(rt::VTable<StrictMockVtable_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StrictMockVtable_2 {
            destroy: StrictMock::<MockAdvancedReducerEditor>::destroy,
            delete: |p0| unsafe {
                StrictMock::<MockAdvancedReducerEditor>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            replace: |p0, p1, p2| unsafe {
                MockAdvancedReducerEditor::replace(p0 as *mut MockAdvancedReducerEditor, p1, p2)
            },
            replace_2: |p0, p1, p2, p3| unsafe {
                MockAdvancedReducerEditor::replace_with_gmock_a2(p0 as *mut MockAdvancedReducerEditor, p1, p2, p3)
            },
            revisit: |p0, p1| unsafe { MockAdvancedReducerEditor::revisit(p0 as *mut MockAdvancedReducerEditor, p1) },
            replace_with_value: |p0, p1, p2, p3, p4| unsafe {
                MockAdvancedReducerEditor::replace_with_value(p0 as *mut MockAdvancedReducerEditor, p1, p2, p3, p4)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictMockVtable_3 {
    pub destroy: unsafe fn(*mut StrictMock<MockReducer>),
    pub delete: unsafe fn(*mut StrictMock<MockReducer>),
    pub reducer_name: unsafe fn(*const StrictMock<MockReducer>) -> *const i8,
    pub finalize: unsafe fn(*mut StrictMock<MockReducer>),
    pub reduce: unsafe fn(*mut StrictMock<MockReducer>, *mut Node) -> Reduction,
}

impl rt::Destroy for StrictMock<MockReducer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictMock<MockReducer>) { StrictMock::<MockReducer>::destroy(this) }
}

pub static STRICT_MOCK_MOCK_REDUCER_VTABLE: rt::Const<(rt::VTable<StrictMockVtable_3>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StrictMockVtable_3 {
            destroy: StrictMock::<MockReducer>::destroy,
            delete: |p0| unsafe {
                StrictMock::<MockReducer>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: |p0| unsafe { MockReducer::reducer_name(p0 as *const MockReducer) },
            finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
            reduce: |p0, p1| unsafe { MockReducer::reduce(p0 as *mut MockReducer, p1) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictMockVtable<MockClass, T = unsafe fn(*mut StrictMock<MockClass>)> {
    pub destroy: unsafe fn(*mut StrictMock<MockClass>),
    pub delete: unsafe fn(*mut StrictMock<MockClass>),
    pub run: T,
}

pub static STRICT_MOCK_MOCK_TASK_VTABLE: rt::Const<(rt::VTable<StrictMockVtable<MockTask>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StrictMockVtable::<MockTask, unsafe fn(*mut StrictMock<MockTask>)> {
            destroy: StrictMock::<MockTask>::destroy,
            delete: |p0| unsafe {
                StrictMock::<MockTask>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { MockTask::run(p0 as *mut MockTask) },
        },
    },));

pub static STRICT_MOCK_MOCK_IDLE_TASK_VTABLE: rt::Const<(
    rt::VTable<StrictMockVtable<MockIdleTask, unsafe fn(*mut StrictMock<MockIdleTask>, f64)>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StrictMockVtable::<MockIdleTask, unsafe fn(*mut StrictMock<MockIdleTask>, f64)> {
        destroy: StrictMock::<MockIdleTask>::destroy,
        delete: |p0| unsafe {
            StrictMock::<MockIdleTask>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: |p0, p1| unsafe { MockIdleTask::run(p0 as *mut MockIdleTask, p1) },
    },
},));

pub static STRICT_MOCK_MOCK_TASK_2_VTABLE: rt::Const<(
    rt::VTable<StrictMockVtable<default_platform_unittest::MockTask>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StrictMockVtable::<
        default_platform_unittest::MockTask,
        unsafe fn(*mut StrictMock<default_platform_unittest::MockTask>),
    > {
        destroy: StrictMock::<default_platform_unittest::MockTask>::destroy,
        delete: |p0| unsafe {
            StrictMock::<default_platform_unittest::MockTask>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: |p0| unsafe { default_platform_unittest::MockTask::run(p0 as *mut default_platform_unittest::MockTask) },
    },
},));

pub static STRICT_MOCK_TEST_BACKGROUND_TASK_VTABLE: rt::Const<(rt::VTable<StrictMockVtable<TestBackgroundTask>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StrictMockVtable::<TestBackgroundTask, unsafe fn(*mut StrictMock<TestBackgroundTask>)> {
            destroy: StrictMock::<TestBackgroundTask>::destroy,
            delete: |p0| unsafe {
                StrictMock::<TestBackgroundTask>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { TestBackgroundTask::run(p0 as *mut TestBackgroundTask) },
        },
    },));
