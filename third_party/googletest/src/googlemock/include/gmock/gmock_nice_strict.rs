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

use std::marker::PhantomData;
use std::ptr;
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::compiler::graph_reducer::{Reducer, Reduction};
use crate::src::compiler::node::Node;
use crate::test_::unittests::compiler::graph_reducer_unittest::{MockAdvancedReducerEditor, MockReducer};
use crate::test_::unittests::libplatform::default_platform_unittest;
use crate::test_::unittests::libplatform::default_platform_unittest::{MockIdleTask, TestBackgroundTask};
use crate::test_::unittests::libplatform::worker_thread_unittest::MockTask;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::Mock;
use rt::{Place as _, Ptr, Text as _};

// We need to mark these classes with this declspec to ensure that
// the empty base class optimization is performed.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NiceMockImpl {
    pub _empty: u8,
}

impl NiceMockImpl {
    #[inline]
    pub unsafe fn construct(&self) { Mock::allow_uninteresting_calls(self.p().raw() as usize); }

    #[inline]
    pub unsafe fn destroy(&self) { Mock::unregister_call_reaction(self.p().raw() as usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictMockImpl<Base> {
    pub _empty: u8,
    pub _of: PhantomData<Base>,
}

impl<Base: Copy> StrictMockImpl<Base> {
    #[inline]
    pub unsafe fn construct(&self) { Mock::fail_uninteresting_calls(self.p().raw() as usize); }

    #[inline]
    pub unsafe fn destroy(&self) { Mock::unregister_call_reaction(self.p().raw() as usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NiceMock {
    pub base: MockAdvancedReducerEditor,
}

rt::derives!(NiceMock, base: MockAdvancedReducerEditor);

impl NiceMock {
    #[inline]
    pub unsafe fn destroy(&self) {
        MockAdvancedReducerEditor::destroy(self);
        self.p().cast::<NiceMockImpl>().destroy();
    }

    #[inline]
    pub unsafe fn construct(&self) {
        self.p().cast::<NiceMockImpl>().construct();
        *self.p().cast::<MockAdvancedReducerEditor>().m() = rt::zeroed!(MockAdvancedReducerEditor);
        MockAdvancedReducerEditor::construct(self);
        self.m().vptr = Ptr::new(rt::table!(NICE_MOCK_VTABLE));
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
    type_info: ptr::null(),
    slots: NiceMockVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        replace: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MockAdvancedReducerEditor).replace(Ptr::new(p1), Ptr::new(p2))
        },
        replace_2: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut MockAdvancedReducerEditor).replace_with_gmock_a2(Ptr::new(p1), Ptr::new(p2), p3)
        },
        revisit: |p0, p1| unsafe { Ptr::new(p0 as *mut MockAdvancedReducerEditor).revisit(Ptr::new(p1)) },
        replace_with_value: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut MockAdvancedReducerEditor).replace_with_value(
                Ptr::new(p1),
                Ptr::new(p2),
                Ptr::new(p3),
                Ptr::new(p4),
            )
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictMock<MockClass> {
    pub base: MockClass,
}

rt::derives!([MockClass: Copy] StrictMock<MockClass>, base: MockClass);

impl StrictMock<MockAdvancedReducerEditor> {
    #[inline]
    pub unsafe fn destroy(&self) {
        MockAdvancedReducerEditor::destroy(self);
        self.p().cast::<StrictMockImpl<MockAdvancedReducerEditor>>().destroy();
    }

    #[inline]
    pub unsafe fn construct(&self) {
        self.p().cast::<StrictMockImpl<MockAdvancedReducerEditor>>().construct();
        *self.p().cast::<MockAdvancedReducerEditor>().m() = rt::zeroed!(MockAdvancedReducerEditor);
        MockAdvancedReducerEditor::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STRICT_MOCK_MOCK_ADVANCED_REDUCER_EDITOR_VTABLE));
    }
}

impl StrictMock<MockReducer> {
    #[inline]
    pub unsafe fn destroy(&self) {
        MockReducer::destroy(self);
        self.p().cast::<StrictMockImpl<MockReducer>>().destroy();
    }

    #[inline]
    pub unsafe fn construct(&self) {
        self.p().cast::<StrictMockImpl<MockReducer>>().construct();
        *self.p().cast::<MockReducer>().m() = rt::zeroed!(MockReducer);
        MockReducer::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STRICT_MOCK_MOCK_REDUCER_VTABLE));
    }
}

impl StrictMock<MockTask> {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<StrictMockVtable<MockTask>>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        MockTask::destroy(self);
        self.p().cast::<StrictMockImpl<MockTask>>().destroy();
    }

    #[inline]
    pub unsafe fn construct(&self) {
        self.p().cast::<StrictMockImpl<MockTask>>().construct();
        *self.p().cast::<MockTask>().m() = rt::zeroed!(MockTask);
        MockTask::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STRICT_MOCK_MOCK_TASK_VTABLE));
    }
}

impl StrictMock<MockIdleTask> {
    #[inline]
    pub unsafe fn destroy(&self) {
        MockIdleTask::destroy(self);
        self.p().cast::<StrictMockImpl<MockIdleTask>>().destroy();
    }

    #[inline]
    pub unsafe fn construct(&self) {
        self.p().cast::<StrictMockImpl<MockIdleTask>>().construct();
        *self.p().cast::<MockIdleTask>().m() = rt::zeroed!(MockIdleTask);
        MockIdleTask::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STRICT_MOCK_MOCK_IDLE_TASK_VTABLE));
    }
}

impl StrictMock<default_platform_unittest::MockTask> {
    #[inline]
    pub unsafe fn destroy(&self) {
        default_platform_unittest::MockTask::destroy(self);
        self.p().cast::<StrictMockImpl<default_platform_unittest::MockTask>>().destroy();
    }

    #[inline]
    pub unsafe fn construct(&self) {
        self.p().cast::<StrictMockImpl<default_platform_unittest::MockTask>>().construct();
        *self.p().cast::<default_platform_unittest::MockTask>().m() = rt::zeroed!(default_platform_unittest::MockTask);
        default_platform_unittest::MockTask::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STRICT_MOCK_MOCK_TASK_2_VTABLE));
    }
}

impl StrictMock<TestBackgroundTask> {
    #[inline]
    pub unsafe fn destroy(&self) {
        TestBackgroundTask::destroy(self);
        self.p().cast::<StrictMockImpl<TestBackgroundTask>>().destroy();
    }

    #[inline]
    pub unsafe fn construct_with_arg1(&self, arg1: Ptr<Ptr<Semaphore>>, arg2: Ptr<Ptr<bool>>) {
        self.p().cast::<StrictMockImpl<TestBackgroundTask>>().construct();
        TestBackgroundTask::construct(self, *arg1, *arg2);
        self.m().vptr = Ptr::new(rt::table!(STRICT_MOCK_TEST_BACKGROUND_TASK_VTABLE));
    }
}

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
        StrictMock::<MockAdvancedReducerEditor>::destroy(&*this)
    }
}

pub static STRICT_MOCK_MOCK_ADVANCED_REDUCER_EDITOR_VTABLE: rt::Const<(rt::VTable<StrictMockVtable_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StrictMockVtable_2 {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            replace: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut MockAdvancedReducerEditor).replace(Ptr::new(p1), Ptr::new(p2))
            },
            replace_2: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut MockAdvancedReducerEditor).replace_with_gmock_a2(Ptr::new(p1), Ptr::new(p2), p3)
            },
            revisit: |p0, p1| unsafe { Ptr::new(p0 as *mut MockAdvancedReducerEditor).revisit(Ptr::new(p1)) },
            replace_with_value: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut MockAdvancedReducerEditor).replace_with_value(
                    Ptr::new(p1),
                    Ptr::new(p2),
                    Ptr::new(p3),
                    Ptr::new(p4),
                )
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
    unsafe fn destroy(this: *mut StrictMock<MockReducer>) { StrictMock::<MockReducer>::destroy(&*this) }
}

pub static STRICT_MOCK_MOCK_REDUCER_VTABLE: rt::Const<(rt::VTable<StrictMockVtable_3>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StrictMockVtable_3 {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            reducer_name: |p0| unsafe { Ptr::new(p0 as *mut MockReducer).reducer_name().raw() as *const i8 },
            finalize: |p0| unsafe { Ptr::new(p0 as *mut Reducer).finalize() },
            reduce: |p0, p1| unsafe { Ptr::new(p0 as *mut MockReducer).reduce(Ptr::new(p1)) },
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
        type_info: ptr::null(),
        slots: StrictMockVtable::<MockTask, unsafe fn(*mut StrictMock<MockTask>)> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { Ptr::new(p0 as *mut MockTask).run() },
        },
    },));

pub static STRICT_MOCK_MOCK_IDLE_TASK_VTABLE: rt::Const<(
    rt::VTable<StrictMockVtable<MockIdleTask, unsafe fn(*mut StrictMock<MockIdleTask>, f64)>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StrictMockVtable::<MockIdleTask, unsafe fn(*mut StrictMock<MockIdleTask>, f64)> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { Ptr::new(p0 as *mut MockIdleTask).run(p1) },
    },
},));

pub static STRICT_MOCK_MOCK_TASK_2_VTABLE: rt::Const<(
    rt::VTable<StrictMockVtable<default_platform_unittest::MockTask>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StrictMockVtable::<
        default_platform_unittest::MockTask,
        unsafe fn(*mut StrictMock<default_platform_unittest::MockTask>),
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { Ptr::new(p0 as *mut default_platform_unittest::MockTask).run() },
    },
},));

pub static STRICT_MOCK_TEST_BACKGROUND_TASK_VTABLE: rt::Const<(rt::VTable<StrictMockVtable<TestBackgroundTask>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StrictMockVtable::<TestBackgroundTask, unsafe fn(*mut StrictMock<TestBackgroundTask>)> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { Ptr::new(p0 as *mut TestBackgroundTask).run() },
        },
    },));
