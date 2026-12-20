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

use crate::src::base::platform::semaphore::Semaphore;
use crate::src::compiler::graph_reducer::{Reducer, Reduction};
use crate::src::compiler::node::Node;
use crate::test_::unittests::compiler::graph_reducer_unittest::{MockAdvancedReducerEditor, MockReducer};
use crate::test_::unittests::libplatform::default_platform_unittest::{MockIdleTask, TestBackgroundTask};
use crate::test_::unittests::libplatform::worker_thread_unittest::MockTask;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::Mock;

// We need to mark these classes with this declspec to ensure that
// the empty base class optimization is performed.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NiceMockImpl_MockAdvancedReducerEditor {
    pub _empty: u8,
}

impl NiceMockImpl_MockAdvancedReducerEditor {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { Mock::AllowUninterestingCalls(this as usize); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mock::UnregisterCallReaction(this as usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictMockImpl<Base> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Base>,
}

impl<Base: Copy> StrictMockImpl<Base> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { Mock::FailUninterestingCalls(this as usize); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mock::UnregisterCallReaction(this as usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NiceMock_MockAdvancedReducerEditor {
    pub base: MockAdvancedReducerEditor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NiceMock_MockAdvancedReducerEditor_vtable {
    pub destroy: unsafe fn(*mut NiceMock_MockAdvancedReducerEditor),
    pub delete: unsafe fn(*mut NiceMock_MockAdvancedReducerEditor),
    pub Replace: unsafe fn(*mut NiceMock_MockAdvancedReducerEditor, *mut Node, *mut Node),
    pub Replace_2: unsafe fn(*mut NiceMock_MockAdvancedReducerEditor, *mut Node, *mut Node, u32),
    pub Revisit: unsafe fn(*mut NiceMock_MockAdvancedReducerEditor, *mut Node),
    pub ReplaceWithValue:
        unsafe fn(*mut NiceMock_MockAdvancedReducerEditor, *mut Node, *mut Node, *mut Node, *mut Node),
}

pub static NiceMock_MockAdvancedReducerEditor_VTABLE: rt::Const<(
    rt::VTable<NiceMock_MockAdvancedReducerEditor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NiceMock_MockAdvancedReducerEditor_vtable {
        destroy: NiceMock_MockAdvancedReducerEditor::dtor,
        delete: |p0| unsafe {
            NiceMock_MockAdvancedReducerEditor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Replace: |p0, p1, p2| unsafe {
            MockAdvancedReducerEditor::Replace(p0 as *mut MockAdvancedReducerEditor, p1, p2)
        },
        Replace_2: |p0, p1, p2, p3| unsafe {
            MockAdvancedReducerEditor::Replace_u32(p0 as *mut MockAdvancedReducerEditor, p1, p2, p3)
        },
        Revisit: |p0, p1| unsafe { MockAdvancedReducerEditor::Revisit(p0 as *mut MockAdvancedReducerEditor, p1) },
        ReplaceWithValue: |p0, p1, p2, p3, p4| unsafe {
            MockAdvancedReducerEditor::ReplaceWithValue(p0 as *mut MockAdvancedReducerEditor, p1, p2, p3, p4)
        },
    },
},));

impl NiceMock_MockAdvancedReducerEditor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MockAdvancedReducerEditor::dtor(this as *mut MockAdvancedReducerEditor);
        NiceMockImpl_MockAdvancedReducerEditor::dtor(this as *mut NiceMockImpl_MockAdvancedReducerEditor);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NiceMockImpl_MockAdvancedReducerEditor::ctor(this as *mut NiceMockImpl_MockAdvancedReducerEditor);
        *(this as *mut MockAdvancedReducerEditor) = rt::zeroed!(MockAdvancedReducerEditor);
        MockAdvancedReducerEditor::ctor(this as *mut MockAdvancedReducerEditor);
        (*this).base.base.vptr = &raw const NiceMock_MockAdvancedReducerEditor_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictMock<MockClass> {
    pub base: MockClass,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictMock_MockAdvancedReducerEditor_vtable {
    pub destroy: unsafe fn(*mut StrictMock<MockAdvancedReducerEditor>),
    pub delete: unsafe fn(*mut StrictMock<MockAdvancedReducerEditor>),
    pub Replace: unsafe fn(*mut StrictMock<MockAdvancedReducerEditor>, *mut Node, *mut Node),
    pub Replace_2: unsafe fn(*mut StrictMock<MockAdvancedReducerEditor>, *mut Node, *mut Node, u32),
    pub Revisit: unsafe fn(*mut StrictMock<MockAdvancedReducerEditor>, *mut Node),
    pub ReplaceWithValue:
        unsafe fn(*mut StrictMock<MockAdvancedReducerEditor>, *mut Node, *mut Node, *mut Node, *mut Node),
}

impl rt::Destroy for StrictMock<MockAdvancedReducerEditor> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictMock<MockAdvancedReducerEditor>) {
        StrictMock::<MockAdvancedReducerEditor>::testing_dtor_a9bd3(this)
    }
}

pub static StrictMock_MockAdvancedReducerEditor_VTABLE: rt::Const<(
    rt::VTable<StrictMock_MockAdvancedReducerEditor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StrictMock_MockAdvancedReducerEditor_vtable {
        destroy: StrictMock::<MockAdvancedReducerEditor>::testing_dtor_a9bd3,
        delete: |p0| unsafe {
            StrictMock::<MockAdvancedReducerEditor>::testing_dtor_a9bd3(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Replace: |p0, p1, p2| unsafe {
            MockAdvancedReducerEditor::Replace(p0 as *mut MockAdvancedReducerEditor, p1, p2)
        },
        Replace_2: |p0, p1, p2, p3| unsafe {
            MockAdvancedReducerEditor::Replace_u32(p0 as *mut MockAdvancedReducerEditor, p1, p2, p3)
        },
        Revisit: |p0, p1| unsafe { MockAdvancedReducerEditor::Revisit(p0 as *mut MockAdvancedReducerEditor, p1) },
        ReplaceWithValue: |p0, p1, p2, p3, p4| unsafe {
            MockAdvancedReducerEditor::ReplaceWithValue(p0 as *mut MockAdvancedReducerEditor, p1, p2, p3, p4)
        },
    },
},));

impl StrictMock<MockAdvancedReducerEditor> {
    #[inline]
    pub unsafe fn testing_dtor_a9bd3(this: *mut Self) {
        MockAdvancedReducerEditor::dtor(this as *mut MockAdvancedReducerEditor);
        StrictMockImpl::<MockAdvancedReducerEditor>::dtor(this as *mut StrictMockImpl<MockAdvancedReducerEditor>);
    }

    #[inline]
    pub unsafe fn testing_ctor_b6eec(this: *mut Self) {
        StrictMockImpl::<MockAdvancedReducerEditor>::ctor(this as *mut StrictMockImpl<MockAdvancedReducerEditor>);
        *(this as *mut MockAdvancedReducerEditor) = rt::zeroed!(MockAdvancedReducerEditor);
        MockAdvancedReducerEditor::ctor(this as *mut MockAdvancedReducerEditor);
        (*this).base.base.vptr = &raw const StrictMock_MockAdvancedReducerEditor_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictMock_MockReducer_vtable {
    pub destroy: unsafe fn(*mut StrictMock<MockReducer>),
    pub delete: unsafe fn(*mut StrictMock<MockReducer>),
    pub reducer_name: unsafe fn(*const StrictMock<MockReducer>) -> *const i8,
    pub Finalize: unsafe fn(*mut StrictMock<MockReducer>),
    pub Reduce: unsafe fn(*mut StrictMock<MockReducer>, *mut Node) -> Reduction,
}

impl rt::Destroy for StrictMock<MockReducer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictMock<MockReducer>) { StrictMock::<MockReducer>::testing_dtor_68102(this) }
}

pub static StrictMock_MockReducer_VTABLE: rt::Const<(rt::VTable<StrictMock_MockReducer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StrictMock_MockReducer_vtable {
            destroy: StrictMock::<MockReducer>::testing_dtor_68102,
            delete: |p0| unsafe {
                StrictMock::<MockReducer>::testing_dtor_68102(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: |p0| unsafe { MockReducer::reducer_name(p0 as *const MockReducer) },
            Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
            Reduce: |p0, p1| unsafe { MockReducer::Reduce(p0 as *mut MockReducer, p1) },
        },
    },));

impl StrictMock<MockReducer> {
    #[inline]
    pub unsafe fn testing_dtor_68102(this: *mut Self) {
        MockReducer::dtor(this as *mut MockReducer);
        StrictMockImpl::<MockReducer>::dtor(this as *mut StrictMockImpl<MockReducer>);
    }

    #[inline]
    pub unsafe fn testing_ctor_35c1c(this: *mut Self) {
        StrictMockImpl::<MockReducer>::ctor(this as *mut StrictMockImpl<MockReducer>);
        *(this as *mut MockReducer) = rt::zeroed!(MockReducer);
        MockReducer::ctor(this as *mut MockReducer);
        (*this).base.base.vptr = &raw const StrictMock_MockReducer_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictMock_vtable<MockClass, T> {
    pub destroy: unsafe fn(*mut StrictMock<MockClass>),
    pub delete: unsafe fn(*mut StrictMock<MockClass>),
    pub Run: T,
}

pub type testing_StrictMock_MockTask_vtable_b4bc2 = StrictMock_vtable<MockTask, unsafe fn(*mut StrictMock<MockTask>)>;

pub static testing_StrictMock_MockTask_VTABLE_80f81: rt::Const<
    (rt::VTable<testing_StrictMock_MockTask_vtable_b4bc2>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: testing_StrictMock_MockTask_vtable_b4bc2 {
        destroy: StrictMock::<MockTask>::testing_dtor_e5574,
        delete: |p0| unsafe {
            StrictMock::<MockTask>::testing_dtor_e5574(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0| unsafe { MockTask::Run(p0 as *mut MockTask) },
    },
},));

impl StrictMock<MockTask> {
    #[inline]
    pub unsafe fn testing_dtor_e5574(this: *mut Self) {
        MockTask::dtor(this as *mut MockTask);
        StrictMockImpl::<MockTask>::dtor(this as *mut StrictMockImpl<MockTask>);
    }

    #[inline]
    pub unsafe fn testing_ctor_62251(this: *mut Self) {
        StrictMockImpl::<MockTask>::ctor(this as *mut StrictMockImpl<MockTask>);
        *(this as *mut MockTask) = rt::zeroed!(MockTask);
        MockTask::ctor(this as *mut MockTask);
        (*this).base.base.vptr = &raw const testing_StrictMock_MockTask_VTABLE_80f81.0.0.slots as *const rt::Table;
    }
}

pub type StrictMock_MockIdleTask_vtable =
    StrictMock_vtable<MockIdleTask, unsafe fn(*mut StrictMock<MockIdleTask>, f64)>;

pub static StrictMock_MockIdleTask_VTABLE: rt::Const<(rt::VTable<StrictMock_MockIdleTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StrictMock_MockIdleTask_vtable {
            destroy: StrictMock::<MockIdleTask>::testing_dtor_05d25,
            delete: |p0| unsafe {
                StrictMock::<MockIdleTask>::testing_dtor_05d25(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0, p1| unsafe { MockIdleTask::Run(p0 as *mut MockIdleTask, p1) },
        },
    },));

impl StrictMock<MockIdleTask> {
    #[inline]
    pub unsafe fn testing_dtor_05d25(this: *mut Self) {
        MockIdleTask::dtor(this as *mut MockIdleTask);
        StrictMockImpl::<MockIdleTask>::dtor(this as *mut StrictMockImpl<MockIdleTask>);
    }

    #[inline]
    pub unsafe fn testing_ctor_e4058(this: *mut Self) {
        StrictMockImpl::<MockIdleTask>::ctor(this as *mut StrictMockImpl<MockIdleTask>);
        *(this as *mut MockIdleTask) = rt::zeroed!(MockIdleTask);
        MockIdleTask::ctor(this as *mut MockIdleTask);
        (*this).base.base.vptr = &raw const StrictMock_MockIdleTask_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub type testing_StrictMock_MockTask_vtable_e9f5c = StrictMock_vtable<
    crate::test_::unittests::libplatform::default_platform_unittest::MockTask,
    unsafe fn(*mut StrictMock<crate::test_::unittests::libplatform::default_platform_unittest::MockTask>),
>;

pub static testing_StrictMock_MockTask_VTABLE_fe0f1: rt::Const<
    (rt::VTable<testing_StrictMock_MockTask_vtable_e9f5c>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: testing_StrictMock_MockTask_vtable_e9f5c {
        destroy:
            StrictMock::<crate::test_::unittests::libplatform::default_platform_unittest::MockTask>::testing_dtor_d3411,
        delete: |p0| unsafe {
            StrictMock::<crate::test_::unittests::libplatform::default_platform_unittest::MockTask>::testing_dtor_d3411(
                p0,
            );
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0| unsafe {
            crate::test_::unittests::libplatform::default_platform_unittest::MockTask::Run(
                p0 as *mut crate::test_::unittests::libplatform::default_platform_unittest::MockTask,
            )
        },
    },
},));

impl StrictMock<crate::test_::unittests::libplatform::default_platform_unittest::MockTask> {
    #[inline]
    pub unsafe fn testing_dtor_d3411(this: *mut Self) {
        crate::test_::unittests::libplatform::default_platform_unittest::MockTask::dtor(
            this as *mut crate::test_::unittests::libplatform::default_platform_unittest::MockTask,
        );
        StrictMockImpl::<crate::test_::unittests::libplatform::default_platform_unittest::MockTask>::dtor(
            this as *mut StrictMockImpl<crate::test_::unittests::libplatform::default_platform_unittest::MockTask>,
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_4a917(this: *mut Self) {
        StrictMockImpl::<crate::test_::unittests::libplatform::default_platform_unittest::MockTask>::ctor(
            this as *mut StrictMockImpl<crate::test_::unittests::libplatform::default_platform_unittest::MockTask>,
        );
        *(this as *mut crate::test_::unittests::libplatform::default_platform_unittest::MockTask) =
            rt::zeroed!(crate::test_::unittests::libplatform::default_platform_unittest::MockTask);
        crate::test_::unittests::libplatform::default_platform_unittest::MockTask::ctor(
            this as *mut crate::test_::unittests::libplatform::default_platform_unittest::MockTask,
        );
        (*this).base.base.vptr = &raw const testing_StrictMock_MockTask_VTABLE_fe0f1.0.0.slots as *const rt::Table;
    }
}

pub type StrictMock_TestBackgroundTask_vtable =
    StrictMock_vtable<TestBackgroundTask, unsafe fn(*mut StrictMock<TestBackgroundTask>)>;

pub static StrictMock_TestBackgroundTask_VTABLE: rt::Const<(rt::VTable<StrictMock_TestBackgroundTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StrictMock_TestBackgroundTask_vtable {
            destroy: StrictMock::<TestBackgroundTask>::testing_dtor_a293e,
            delete: |p0| unsafe {
                StrictMock::<TestBackgroundTask>::testing_dtor_a293e(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0| unsafe { TestBackgroundTask::Run(p0 as *mut TestBackgroundTask) },
        },
    },));

impl StrictMock<TestBackgroundTask> {
    #[inline]
    pub unsafe fn testing_dtor_a293e(this: *mut Self) {
        TestBackgroundTask::dtor(this as *mut TestBackgroundTask);
        StrictMockImpl::<TestBackgroundTask>::dtor(this as *mut StrictMockImpl<TestBackgroundTask>);
    }

    #[inline]
    pub unsafe fn ctor_Semaphore_ptr_bool_ptr(this: *mut Self, arg1: *mut *mut Semaphore, arg2: *mut *mut bool) {
        StrictMockImpl::<TestBackgroundTask>::ctor(this as *mut StrictMockImpl<TestBackgroundTask>);
        TestBackgroundTask::ctor(this as *mut TestBackgroundTask, *arg1, *arg2);
        (*this).base.base.vptr = &raw const StrictMock_TestBackgroundTask_VTABLE.0.0.slots as *const rt::Table;
    }
}
