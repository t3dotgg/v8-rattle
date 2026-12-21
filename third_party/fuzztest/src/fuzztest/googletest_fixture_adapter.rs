// Copyright 2022 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/googletest_fixture_adapter.h

use std::ptr;
use crate::experimental::fuzztests::modules_fuzztest::ModuleGraphTest;
use crate::test_::unittests::compiler::simplified_lowering_unittest::SimplifiedLoweringTest;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithNativeContext, TestWithPlatform, TestWithZone};
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixtureVtable};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestSetupShouldBeSpelledSetUp};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFixtureAdapter<Fixture> {
    pub base_fixture: Fixture,
    pub base_instantiation_type: PerFuzzTestFixture,
}

rt::derives!([Fixture: Copy] GoogleTestFixtureAdapter<Fixture>, base_fixture: Fixture);

impl GoogleTestFixtureAdapter<ModuleGraphTest> {
    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        ModuleGraphTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(1);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(GOOGLE_TEST_FIXTURE_ADAPTER_MODULE_GRAPH_TEST_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) { ModuleGraphTest::destroy(self); }

    #[inline]
    pub unsafe fn set_up_test_suite() {}

    #[inline]
    pub unsafe fn tear_down_test_suite() {}
}

impl GoogleTestFixtureAdapter<TestWithContext> {
    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(1);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_CONTEXT_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self);
    }

    #[inline]
    pub unsafe fn set_up_test_suite() {}

    #[inline]
    pub unsafe fn tear_down_test_suite() {}
}

impl GoogleTestFixtureAdapter<TestWithPlatform> {
    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        TestWithPlatform::construct(self);
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(1);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_PLATFORM_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) { TestWithPlatform::destroy(self); }

    #[inline]
    pub unsafe fn set_up_test_suite() {}

    #[inline]
    pub unsafe fn tear_down_test_suite() {}
}

impl GoogleTestFixtureAdapter<TestWithNativeContext> {
    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(1);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_NATIVE_CONTEXT_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) { TestWithNativeContext::destroy(self); }

    #[inline]
    pub unsafe fn set_up_test_suite() {}

    #[inline]
    pub unsafe fn tear_down_test_suite() {}
}

impl GoogleTestFixtureAdapter<TestWithZone> {
    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(1);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_ZONE_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) { TestWithZone::destroy(self); }

    #[inline]
    pub unsafe fn set_up_test_suite() {}

    #[inline]
    pub unsafe fn tear_down_test_suite() {}
}

impl GoogleTestFixtureAdapter<SimplifiedLoweringTest> {
    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        SimplifiedLoweringTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(1);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(GOOGLE_TEST_FIXTURE_ADAPTER_SIMPLIFIED_LOWERING_TEST_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) { SimplifiedLoweringTest::destroy(self); }

    #[inline]
    pub unsafe fn set_up_test_suite() {}

    #[inline]
    pub unsafe fn tear_down_test_suite() {}
}

impl<Fixture: Copy> GoogleTestFixtureAdapter<Fixture> {
    #[inline]
    pub unsafe fn set_up(&self) { self.p().cast::<Test>().set_up(); }

    #[inline]
    pub unsafe fn tear_down(&self) { self.p().cast::<Test>().tear_down(); }

    #[inline]
    pub unsafe fn test_body(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFixtureAdapterVtable<Fixture> {
    pub destroy: unsafe fn(*mut GoogleTestFixtureAdapter<Fixture>),
    pub delete: unsafe fn(*mut GoogleTestFixtureAdapter<Fixture>),
    pub set_up: unsafe fn(*mut GoogleTestFixtureAdapter<Fixture>),
    pub tear_down: unsafe fn(*mut GoogleTestFixtureAdapter<Fixture>),
    pub test_body: unsafe fn(*mut GoogleTestFixtureAdapter<Fixture>),
    pub setup: unsafe fn(*mut GoogleTestFixtureAdapter<Fixture>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GOOGLE_TEST_FIXTURE_ADAPTER_MODULE_GRAPH_TEST_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable<ModuleGraphTest>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(GoogleTestFixtureAdapter<ModuleGraphTest>, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<ModuleGraphTest> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { (*p0).set_up() },
            tear_down: |p0| unsafe { (*p0).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(GoogleTestFixtureAdapter<ModuleGraphTest>, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapter<ModuleGraphTest>, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapter<ModuleGraphTest>, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(GoogleTestFixtureAdapter<ModuleGraphTest>, base_instantiation_type) as isize),
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<ModuleGraphTest>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<ModuleGraphTest>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<ModuleGraphTest>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<ModuleGraphTest>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<ModuleGraphTest>, base_instantiation_type))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<ModuleGraphTest>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<ModuleGraphTest>>()
                    .set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<ModuleGraphTest>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<ModuleGraphTest>>()
                    .tear_down()
            },
        },
    },
));

pub static GOOGLE_TEST_FIXTURE_ADAPTER_MODULE_GRAPH_TEST_VTT: rt::Const<[Ptr<rt::Table>; 2]> = rt::Const::new([
    Ptr::new(rt::table!(GOOGLE_TEST_FIXTURE_ADAPTER_MODULE_GRAPH_TEST_VTABLE)),
    Ptr::new(rt::table!(GOOGLE_TEST_FIXTURE_ADAPTER_MODULE_GRAPH_TEST_VTABLE, 1)),
]);

pub static GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_CONTEXT_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable<TestWithContext>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(GoogleTestFixtureAdapter<TestWithContext>, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<TestWithContext> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { (*p0).set_up() },
            tear_down: |p0| unsafe { (*p0).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(GoogleTestFixtureAdapter<TestWithContext>, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapter<TestWithContext>, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapter<TestWithContext>, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(GoogleTestFixtureAdapter<TestWithContext>, base_instantiation_type) as isize),
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<TestWithContext>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<TestWithContext>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<TestWithContext>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<TestWithContext>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<TestWithContext>, base_instantiation_type))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<TestWithContext>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<TestWithContext>>()
                    .set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<TestWithContext>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<TestWithContext>>()
                    .tear_down()
            },
        },
    },
));

pub static GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_CONTEXT_VTT: rt::Const<[Ptr<rt::Table>; 2]> = rt::Const::new([
    Ptr::new(rt::table!(GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_CONTEXT_VTABLE)),
    Ptr::new(rt::table!(GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_CONTEXT_VTABLE, 1)),
]);

pub static GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_PLATFORM_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable<TestWithPlatform>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(GoogleTestFixtureAdapter<TestWithPlatform>, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<TestWithPlatform> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { (*p0).set_up() },
            tear_down: |p0| unsafe { (*p0).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(GoogleTestFixtureAdapter<TestWithPlatform>, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapter<TestWithPlatform>, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapter<TestWithPlatform>, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(GoogleTestFixtureAdapter<TestWithPlatform>, base_instantiation_type) as isize),
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<TestWithPlatform>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<TestWithPlatform>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<TestWithPlatform>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<TestWithPlatform>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<TestWithPlatform>, base_instantiation_type))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<TestWithPlatform>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<TestWithPlatform>>()
                    .set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<TestWithPlatform>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<TestWithPlatform>>()
                    .tear_down()
            },
        },
    },
));

pub static GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_PLATFORM_VTT: rt::Const<[Ptr<rt::Table>; 2]> = rt::Const::new([
    Ptr::new(rt::table!(GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_PLATFORM_VTABLE)),
    Ptr::new(rt::table!(GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_PLATFORM_VTABLE, 1)),
]);

pub static GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_NATIVE_CONTEXT_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable<TestWithNativeContext>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<TestWithNativeContext> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { (*p0).set_up() },
            tear_down: |p0| unsafe { (*p0).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type) as isize),
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<TestWithNativeContext>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<TestWithNativeContext>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<TestWithNativeContext>>()
                    .set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<TestWithNativeContext>>()
                    .tear_down()
            },
        },
    },
));

pub static GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_NATIVE_CONTEXT_VTT: rt::Const<[Ptr<rt::Table>; 2]> = rt::Const::new([
    Ptr::new(rt::table!(GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_NATIVE_CONTEXT_VTABLE)),
    Ptr::new(rt::table!(GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_NATIVE_CONTEXT_VTABLE, 1)),
]);

pub static GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_ZONE_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable<TestWithZone>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(GoogleTestFixtureAdapter<TestWithZone>, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<TestWithZone> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { (*p0).set_up() },
            tear_down: |p0| unsafe { (*p0).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(GoogleTestFixtureAdapter<TestWithZone>, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapter<TestWithZone>, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapter<TestWithZone>, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(GoogleTestFixtureAdapter<TestWithZone>, base_instantiation_type) as isize),
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<TestWithZone>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<TestWithZone>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<TestWithZone>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<TestWithZone>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<TestWithZone>, base_instantiation_type))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<TestWithZone>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<TestWithZone>>()
                    .set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<TestWithZone>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<TestWithZone>>()
                    .tear_down()
            },
        },
    },
));

pub static GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_ZONE_VTT: rt::Const<[Ptr<rt::Table>; 2]> = rt::Const::new([
    Ptr::new(rt::table!(GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_ZONE_VTABLE)),
    Ptr::new(rt::table!(GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_ZONE_VTABLE, 1)),
]);

pub static GOOGLE_TEST_FIXTURE_ADAPTER_SIMPLIFIED_LOWERING_TEST_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable<SimplifiedLoweringTest>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(GoogleTestFixtureAdapter<SimplifiedLoweringTest>, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<SimplifiedLoweringTest> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { (*p0).set_up() },
            tear_down: |p0| unsafe { (*p0).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(GoogleTestFixtureAdapter<SimplifiedLoweringTest>, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapter<SimplifiedLoweringTest>, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapter<SimplifiedLoweringTest>, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(GoogleTestFixtureAdapter<SimplifiedLoweringTest>, base_instantiation_type)
            as isize),
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<SimplifiedLoweringTest>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<SimplifiedLoweringTest>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<SimplifiedLoweringTest>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<SimplifiedLoweringTest>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<SimplifiedLoweringTest>, base_instantiation_type))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<SimplifiedLoweringTest>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<SimplifiedLoweringTest>>()
                    .set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<SimplifiedLoweringTest>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<SimplifiedLoweringTest>>()
                    .tear_down()
            },
        },
    },
));

pub static GOOGLE_TEST_FIXTURE_ADAPTER_SIMPLIFIED_LOWERING_TEST_VTT: rt::Const<[Ptr<rt::Table>; 2]> = rt::Const::new([
    Ptr::new(rt::table!(GOOGLE_TEST_FIXTURE_ADAPTER_SIMPLIFIED_LOWERING_TEST_VTABLE)),
    Ptr::new(rt::table!(GOOGLE_TEST_FIXTURE_ADAPTER_SIMPLIFIED_LOWERING_TEST_VTABLE, 1)),
]);
