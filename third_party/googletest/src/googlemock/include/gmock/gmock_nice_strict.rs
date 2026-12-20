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
pub struct StrictMockImpl_MockAdvancedReducerEditor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictMockImpl_MockReducer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_StrictMockImpl_MockTask_50e1d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictMockImpl_MockIdleTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_StrictMockImpl_MockTask_78672 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictMockImpl_TestBackgroundTask {
    pub _empty: u8,
}

impl StrictMockImpl_MockAdvancedReducerEditor {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { Mock::FailUninterestingCalls(this as usize); }
}

impl StrictMockImpl_MockReducer {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { Mock::FailUninterestingCalls(this as usize); }
}

impl internal_StrictMockImpl_MockTask_50e1d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { Mock::FailUninterestingCalls(this as usize); }
}

impl StrictMockImpl_MockIdleTask {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { Mock::FailUninterestingCalls(this as usize); }
}

impl internal_StrictMockImpl_MockTask_78672 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { Mock::FailUninterestingCalls(this as usize); }
}

impl StrictMockImpl_TestBackgroundTask {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { Mock::FailUninterestingCalls(this as usize); }
}

impl StrictMockImpl_MockAdvancedReducerEditor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mock::UnregisterCallReaction(this as usize); }
}

impl StrictMockImpl_MockReducer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mock::UnregisterCallReaction(this as usize); }
}

impl internal_StrictMockImpl_MockTask_50e1d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mock::UnregisterCallReaction(this as usize); }
}

impl StrictMockImpl_MockIdleTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mock::UnregisterCallReaction(this as usize); }
}

impl internal_StrictMockImpl_MockTask_78672 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mock::UnregisterCallReaction(this as usize); }
}

impl StrictMockImpl_TestBackgroundTask {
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
pub struct StrictMock_MockAdvancedReducerEditor {
    pub base: MockAdvancedReducerEditor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictMock_MockAdvancedReducerEditor_vtable {
    pub destroy: unsafe fn(*mut StrictMock_MockAdvancedReducerEditor),
    pub delete: unsafe fn(*mut StrictMock_MockAdvancedReducerEditor),
    pub Replace: unsafe fn(*mut StrictMock_MockAdvancedReducerEditor, *mut Node, *mut Node),
    pub Replace_2: unsafe fn(*mut StrictMock_MockAdvancedReducerEditor, *mut Node, *mut Node, u32),
    pub Revisit: unsafe fn(*mut StrictMock_MockAdvancedReducerEditor, *mut Node),
    pub ReplaceWithValue:
        unsafe fn(*mut StrictMock_MockAdvancedReducerEditor, *mut Node, *mut Node, *mut Node, *mut Node),
}

impl rt::Destroy for StrictMock_MockAdvancedReducerEditor {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictMock_MockAdvancedReducerEditor) {
        StrictMock_MockAdvancedReducerEditor::dtor(this)
    }
}

pub static StrictMock_MockAdvancedReducerEditor_VTABLE: rt::Const<(
    rt::VTable<StrictMock_MockAdvancedReducerEditor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StrictMock_MockAdvancedReducerEditor_vtable {
        destroy: StrictMock_MockAdvancedReducerEditor::dtor,
        delete: |p0| unsafe {
            StrictMock_MockAdvancedReducerEditor::dtor(p0);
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

impl StrictMock_MockAdvancedReducerEditor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MockAdvancedReducerEditor::dtor(this as *mut MockAdvancedReducerEditor);
        StrictMockImpl_MockAdvancedReducerEditor::dtor(this as *mut StrictMockImpl_MockAdvancedReducerEditor);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictMock_MockReducer {
    pub base: MockReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictMock_MockReducer_vtable {
    pub destroy: unsafe fn(*mut StrictMock_MockReducer),
    pub delete: unsafe fn(*mut StrictMock_MockReducer),
    pub reducer_name: unsafe fn(*const StrictMock_MockReducer) -> *const i8,
    pub Finalize: unsafe fn(*mut StrictMock_MockReducer),
    pub Reduce: unsafe fn(*mut StrictMock_MockReducer, *mut Node) -> Reduction,
}

impl rt::Destroy for StrictMock_MockReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictMock_MockReducer) { StrictMock_MockReducer::dtor(this) }
}

pub static StrictMock_MockReducer_VTABLE: rt::Const<(rt::VTable<StrictMock_MockReducer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StrictMock_MockReducer_vtable {
            destroy: StrictMock_MockReducer::dtor,
            delete: |p0| unsafe {
                StrictMock_MockReducer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: |p0| unsafe { MockReducer::reducer_name(p0 as *const MockReducer) },
            Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
            Reduce: |p0, p1| unsafe { MockReducer::Reduce(p0 as *mut MockReducer, p1) },
        },
    },));

impl StrictMock_MockReducer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MockReducer::dtor(this as *mut MockReducer);
        StrictMockImpl_MockReducer::dtor(this as *mut StrictMockImpl_MockReducer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_StrictMock_MockTask_19452 {
    pub base: MockTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_StrictMock_MockTask_vtable_b4bc2 {
    pub destroy: unsafe fn(*mut testing_StrictMock_MockTask_19452),
    pub delete: unsafe fn(*mut testing_StrictMock_MockTask_19452),
    pub Run: unsafe fn(*mut testing_StrictMock_MockTask_19452),
}

pub static testing_StrictMock_MockTask_VTABLE_80f81: rt::Const<
    (rt::VTable<testing_StrictMock_MockTask_vtable_b4bc2>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: testing_StrictMock_MockTask_vtable_b4bc2 {
        destroy: testing_StrictMock_MockTask_19452::dtor,
        delete: |p0| unsafe {
            testing_StrictMock_MockTask_19452::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0| unsafe { MockTask::Run(p0 as *mut MockTask) },
    },
},));

impl testing_StrictMock_MockTask_19452 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MockTask::dtor(this as *mut MockTask);
        internal_StrictMockImpl_MockTask_50e1d::dtor(this as *mut internal_StrictMockImpl_MockTask_50e1d);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictMock_MockIdleTask {
    pub base: MockIdleTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictMock_MockIdleTask_vtable {
    pub destroy: unsafe fn(*mut StrictMock_MockIdleTask),
    pub delete: unsafe fn(*mut StrictMock_MockIdleTask),
    pub Run: unsafe fn(*mut StrictMock_MockIdleTask, f64),
}

pub static StrictMock_MockIdleTask_VTABLE: rt::Const<(rt::VTable<StrictMock_MockIdleTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StrictMock_MockIdleTask_vtable {
            destroy: StrictMock_MockIdleTask::dtor,
            delete: |p0| unsafe {
                StrictMock_MockIdleTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0, p1| unsafe { MockIdleTask::Run(p0 as *mut MockIdleTask, p1) },
        },
    },));

impl StrictMock_MockIdleTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MockIdleTask::dtor(this as *mut MockIdleTask);
        StrictMockImpl_MockIdleTask::dtor(this as *mut StrictMockImpl_MockIdleTask);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_StrictMock_MockTask_0e1d6 {
    pub base: crate::test_::unittests::libplatform::default_platform_unittest::MockTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_StrictMock_MockTask_vtable_e9f5c {
    pub destroy: unsafe fn(*mut testing_StrictMock_MockTask_0e1d6),
    pub delete: unsafe fn(*mut testing_StrictMock_MockTask_0e1d6),
    pub Run: unsafe fn(*mut testing_StrictMock_MockTask_0e1d6),
}

pub static testing_StrictMock_MockTask_VTABLE_fe0f1: rt::Const<
    (rt::VTable<testing_StrictMock_MockTask_vtable_e9f5c>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: testing_StrictMock_MockTask_vtable_e9f5c {
        destroy: testing_StrictMock_MockTask_0e1d6::dtor,
        delete: |p0| unsafe {
            testing_StrictMock_MockTask_0e1d6::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0| unsafe {
            crate::test_::unittests::libplatform::default_platform_unittest::MockTask::Run(
                p0 as *mut crate::test_::unittests::libplatform::default_platform_unittest::MockTask,
            )
        },
    },
},));

impl testing_StrictMock_MockTask_0e1d6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        crate::test_::unittests::libplatform::default_platform_unittest::MockTask::dtor(
            this as *mut crate::test_::unittests::libplatform::default_platform_unittest::MockTask,
        );
        internal_StrictMockImpl_MockTask_78672::dtor(this as *mut internal_StrictMockImpl_MockTask_78672);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictMock_TestBackgroundTask {
    pub base: TestBackgroundTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictMock_TestBackgroundTask_vtable {
    pub destroy: unsafe fn(*mut StrictMock_TestBackgroundTask),
    pub delete: unsafe fn(*mut StrictMock_TestBackgroundTask),
    pub Run: unsafe fn(*mut StrictMock_TestBackgroundTask),
}

pub static StrictMock_TestBackgroundTask_VTABLE: rt::Const<(rt::VTable<StrictMock_TestBackgroundTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StrictMock_TestBackgroundTask_vtable {
            destroy: StrictMock_TestBackgroundTask::dtor,
            delete: |p0| unsafe {
                StrictMock_TestBackgroundTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0| unsafe { TestBackgroundTask::Run(p0 as *mut TestBackgroundTask) },
        },
    },));

impl StrictMock_TestBackgroundTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestBackgroundTask::dtor(this as *mut TestBackgroundTask);
        StrictMockImpl_TestBackgroundTask::dtor(this as *mut StrictMockImpl_TestBackgroundTask);
    }
}

impl StrictMock_MockAdvancedReducerEditor {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StrictMockImpl_MockAdvancedReducerEditor::ctor(this as *mut StrictMockImpl_MockAdvancedReducerEditor);
        *(this as *mut MockAdvancedReducerEditor) = rt::zeroed!(MockAdvancedReducerEditor);
        MockAdvancedReducerEditor::ctor(this as *mut MockAdvancedReducerEditor);
        (*this).base.base.vptr = &raw const StrictMock_MockAdvancedReducerEditor_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl StrictMock_MockReducer {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StrictMockImpl_MockReducer::ctor(this as *mut StrictMockImpl_MockReducer);
        *(this as *mut MockReducer) = rt::zeroed!(MockReducer);
        MockReducer::ctor(this as *mut MockReducer);
        (*this).base.base.vptr = &raw const StrictMock_MockReducer_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl testing_StrictMock_MockTask_19452 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_StrictMockImpl_MockTask_50e1d::ctor(this as *mut internal_StrictMockImpl_MockTask_50e1d);
        *(this as *mut MockTask) = rt::zeroed!(MockTask);
        MockTask::ctor(this as *mut MockTask);
        (*this).base.base.vptr = &raw const testing_StrictMock_MockTask_VTABLE_80f81.0.0.slots as *const rt::Table;
    }
}

impl StrictMock_MockIdleTask {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StrictMockImpl_MockIdleTask::ctor(this as *mut StrictMockImpl_MockIdleTask);
        *(this as *mut MockIdleTask) = rt::zeroed!(MockIdleTask);
        MockIdleTask::ctor(this as *mut MockIdleTask);
        (*this).base.base.vptr = &raw const StrictMock_MockIdleTask_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl testing_StrictMock_MockTask_0e1d6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_StrictMockImpl_MockTask_78672::ctor(this as *mut internal_StrictMockImpl_MockTask_78672);
        *(this as *mut crate::test_::unittests::libplatform::default_platform_unittest::MockTask) =
            rt::zeroed!(crate::test_::unittests::libplatform::default_platform_unittest::MockTask);
        crate::test_::unittests::libplatform::default_platform_unittest::MockTask::ctor(
            this as *mut crate::test_::unittests::libplatform::default_platform_unittest::MockTask,
        );
        (*this).base.base.vptr = &raw const testing_StrictMock_MockTask_VTABLE_fe0f1.0.0.slots as *const rt::Table;
    }
}

impl StrictMock_TestBackgroundTask {
    #[inline]
    pub unsafe fn ctor_Semaphore_ptr_bool_ptr(this: *mut Self, arg1: *mut *mut Semaphore, arg2: *mut *mut bool) {
        StrictMockImpl_TestBackgroundTask::ctor(this as *mut StrictMockImpl_TestBackgroundTask);
        TestBackgroundTask::ctor(this as *mut TestBackgroundTask, *arg1, *arg2);
        (*this).base.base.vptr = &raw const StrictMock_TestBackgroundTask_VTABLE.0.0.slots as *const rt::Table;
    }
}
