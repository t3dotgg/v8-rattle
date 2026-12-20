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

use crate::experimental::fuzztests::modules_fuzztest::ModuleGraphTest;
use crate::test_::unittests::compiler::simplified_lowering_unittest::SimplifiedLoweringTest;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithNativeContext, TestWithPlatform, TestWithZone};
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{
    PerFuzzTestFixture, PerFuzzTestFixtureVtable, SetUp, TearDown,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestSetupShouldBeSpelledSetUp};
use rt::offset_of;

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self);
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFixtureAdapter<Fixture> {
    pub base_fixture: Fixture,
    pub base_instantiation_type: PerFuzzTestFixture,
}

impl<Fixture: Copy> GoogleTestFixtureAdapter<Fixture> {
    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table)
    where
        Fixture: Construct,
    {
        <Fixture as Construct>::construct(this as *mut Fixture);
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(1);
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table)
    where
        Fixture: Destroy,
    {
        <Fixture as Destroy>::destroy(this as *mut Fixture);
    }
}

impl GoogleTestFixtureAdapter<ModuleGraphTest> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, GOOGLE_TEST_FIXTURE_ADAPTER_MODULE_GRAPH_TEST_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::destroy(
            (this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn set_up(this: *mut Self) { Test::set_up(this as *mut Test); }

    #[inline]
    pub unsafe fn tear_down(this: *mut Self) { Test::tear_down(this as *mut Test); }

    #[inline]
    pub unsafe fn set_up_test_suite() {}

    #[inline]
    pub unsafe fn tear_down_test_suite() {}

    #[inline]
    pub unsafe fn test_body(this: *mut Self) {}
}

impl GoogleTestFixtureAdapter<TestWithContext> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_CONTEXT_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::destroy(
            (this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn set_up(this: *mut Self) { Test::set_up(this as *mut Test); }

    #[inline]
    pub unsafe fn tear_down(this: *mut Self) { Test::tear_down(this as *mut Test); }

    #[inline]
    pub unsafe fn set_up_test_suite() {}

    #[inline]
    pub unsafe fn tear_down_test_suite() {}

    #[inline]
    pub unsafe fn test_body(this: *mut Self) {}
}

impl GoogleTestFixtureAdapter<TestWithPlatform> {
    #[inline]
    pub unsafe fn construct_base_test_with_platform(this: *mut Self, vtt: *const *const rt::Table) {
        TestWithPlatform::construct(this as *mut TestWithPlatform);
        (*this).base_fixture.base.vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(1);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_PLATFORM_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::destroy(
            (this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn set_up(this: *mut Self) { Test::set_up(this as *mut Test); }

    #[inline]
    pub unsafe fn tear_down(this: *mut Self) { Test::tear_down(this as *mut Test); }

    #[inline]
    pub unsafe fn set_up_test_suite() {}

    #[inline]
    pub unsafe fn tear_down_test_suite() {}

    #[inline]
    pub unsafe fn test_body(this: *mut Self) {}
}

impl GoogleTestFixtureAdapter<TestWithNativeContext> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(
            this,
            GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_NATIVE_CONTEXT_VTT.p() as *const *const rt::Table,
        );
        PerFuzzTestFixture::destroy(
            (this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn set_up(this: *mut Self) { Test::set_up(this as *mut Test); }

    #[inline]
    pub unsafe fn tear_down(this: *mut Self) { Test::tear_down(this as *mut Test); }

    #[inline]
    pub unsafe fn set_up_test_suite() {}

    #[inline]
    pub unsafe fn tear_down_test_suite() {}

    #[inline]
    pub unsafe fn test_body(this: *mut Self) {}
}

impl GoogleTestFixtureAdapter<TestWithZone> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_ZONE_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::destroy(
            (this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn set_up(this: *mut Self) { Test::set_up(this as *mut Test); }

    #[inline]
    pub unsafe fn tear_down(this: *mut Self) { Test::tear_down(this as *mut Test); }

    #[inline]
    pub unsafe fn set_up_test_suite() {}

    #[inline]
    pub unsafe fn tear_down_test_suite() {}

    #[inline]
    pub unsafe fn test_body(this: *mut Self) {}
}

impl GoogleTestFixtureAdapter<SimplifiedLoweringTest> {
    #[inline]
    pub unsafe fn construct_base_simplified_lowering_test(this: *mut Self, vtt: *const *const rt::Table) {
        SimplifiedLoweringTest::construct(this as *mut SimplifiedLoweringTest, 1);
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(1);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(
            this,
            GOOGLE_TEST_FIXTURE_ADAPTER_SIMPLIFIED_LOWERING_TEST_VTT.p() as *const *const rt::Table,
        );
        PerFuzzTestFixture::destroy(
            (this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn set_up(this: *mut Self) { Test::set_up(this as *mut Test); }

    #[inline]
    pub unsafe fn tear_down(this: *mut Self) { Test::tear_down(this as *mut Test); }

    #[inline]
    pub unsafe fn set_up_test_suite() {}

    #[inline]
    pub unsafe fn tear_down_test_suite() {}

    #[inline]
    pub unsafe fn test_body(this: *mut Self) {}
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
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<ModuleGraphTest> {
            destroy: GoogleTestFixtureAdapter::<ModuleGraphTest>::destroy,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<ModuleGraphTest>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: GoogleTestFixtureAdapter::<ModuleGraphTest>::set_up,
            tear_down: GoogleTestFixtureAdapter::<ModuleGraphTest>::tear_down,
            test_body: GoogleTestFixtureAdapter::<ModuleGraphTest>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(GoogleTestFixtureAdapter<ModuleGraphTest>, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapter<ModuleGraphTest>, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapter<ModuleGraphTest>, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(GoogleTestFixtureAdapter<ModuleGraphTest>, base_instantiation_type) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter::<ModuleGraphTest>::destroy(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter<ModuleGraphTest>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<ModuleGraphTest>,
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<ModuleGraphTest>::destroy(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter<ModuleGraphTest>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<ModuleGraphTest>,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter<ModuleGraphTest>, base_instantiation_type))
                        as *mut rt::c_void,
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<ModuleGraphTest>::set_up(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter<ModuleGraphTest>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<ModuleGraphTest>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<ModuleGraphTest>::tear_down(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter<ModuleGraphTest>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<ModuleGraphTest>,
                )
            },
        },
    },
));

pub static GOOGLE_TEST_FIXTURE_ADAPTER_MODULE_GRAPH_TEST_VTT: rt::Const<[*const rt::Table; 2]> = rt::Const::new([
    rt::table!(GOOGLE_TEST_FIXTURE_ADAPTER_MODULE_GRAPH_TEST_VTABLE),
    rt::table!(GOOGLE_TEST_FIXTURE_ADAPTER_MODULE_GRAPH_TEST_VTABLE, 1),
]);

pub static GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_CONTEXT_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable<TestWithContext>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(GoogleTestFixtureAdapter<TestWithContext>, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<TestWithContext> {
            destroy: GoogleTestFixtureAdapter::<TestWithContext>::destroy,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: GoogleTestFixtureAdapter::<TestWithContext>::set_up,
            tear_down: GoogleTestFixtureAdapter::<TestWithContext>::tear_down,
            test_body: GoogleTestFixtureAdapter::<TestWithContext>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(GoogleTestFixtureAdapter<TestWithContext>, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapter<TestWithContext>, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapter<TestWithContext>, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(GoogleTestFixtureAdapter<TestWithContext>, base_instantiation_type) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::destroy(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter<TestWithContext>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<TestWithContext>,
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::destroy(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter<TestWithContext>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<TestWithContext>,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter<TestWithContext>, base_instantiation_type))
                        as *mut rt::c_void,
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::set_up(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter<TestWithContext>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<TestWithContext>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::tear_down(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter<TestWithContext>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<TestWithContext>,
                )
            },
        },
    },
));

pub static GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_CONTEXT_VTT: rt::Const<[*const rt::Table; 2]> = rt::Const::new([
    rt::table!(GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_CONTEXT_VTABLE),
    rt::table!(GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_CONTEXT_VTABLE, 1),
]);

pub static GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_PLATFORM_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable<TestWithPlatform>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(GoogleTestFixtureAdapter<TestWithPlatform>, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<TestWithPlatform> {
            destroy: GoogleTestFixtureAdapter::<TestWithPlatform>::destroy,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithPlatform>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: GoogleTestFixtureAdapter::<TestWithPlatform>::set_up,
            tear_down: GoogleTestFixtureAdapter::<TestWithPlatform>::tear_down,
            test_body: GoogleTestFixtureAdapter::<TestWithPlatform>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(GoogleTestFixtureAdapter<TestWithPlatform>, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapter<TestWithPlatform>, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapter<TestWithPlatform>, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(GoogleTestFixtureAdapter<TestWithPlatform>, base_instantiation_type) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithPlatform>::destroy(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter<TestWithPlatform>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<TestWithPlatform>,
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithPlatform>::destroy(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter<TestWithPlatform>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<TestWithPlatform>,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter<TestWithPlatform>, base_instantiation_type))
                        as *mut rt::c_void,
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithPlatform>::set_up(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter<TestWithPlatform>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<TestWithPlatform>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithPlatform>::tear_down(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter<TestWithPlatform>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<TestWithPlatform>,
                )
            },
        },
    },
));

pub static GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_PLATFORM_VTT: rt::Const<[*const rt::Table; 2]> = rt::Const::new([
    rt::table!(GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_PLATFORM_VTABLE),
    rt::table!(GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_PLATFORM_VTABLE, 1),
]);

pub static GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_NATIVE_CONTEXT_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable<TestWithNativeContext>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<TestWithNativeContext> {
            destroy: GoogleTestFixtureAdapter::<TestWithNativeContext>::destroy,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithNativeContext>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: GoogleTestFixtureAdapter::<TestWithNativeContext>::set_up,
            tear_down: GoogleTestFixtureAdapter::<TestWithNativeContext>::tear_down,
            test_body: GoogleTestFixtureAdapter::<TestWithNativeContext>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithNativeContext>::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<TestWithNativeContext>,
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithNativeContext>::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<TestWithNativeContext>,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type))
                        as *mut rt::c_void,
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithNativeContext>::set_up(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<TestWithNativeContext>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithNativeContext>::tear_down(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<TestWithNativeContext>,
                )
            },
        },
    },
));

pub static GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_NATIVE_CONTEXT_VTT: rt::Const<[*const rt::Table; 2]> =
    rt::Const::new([
        rt::table!(GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_NATIVE_CONTEXT_VTABLE),
        rt::table!(GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_NATIVE_CONTEXT_VTABLE, 1),
    ]);

pub static GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_ZONE_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable<TestWithZone>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(GoogleTestFixtureAdapter<TestWithZone>, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<TestWithZone> {
            destroy: GoogleTestFixtureAdapter::<TestWithZone>::destroy,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithZone>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: GoogleTestFixtureAdapter::<TestWithZone>::set_up,
            tear_down: GoogleTestFixtureAdapter::<TestWithZone>::tear_down,
            test_body: GoogleTestFixtureAdapter::<TestWithZone>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(GoogleTestFixtureAdapter<TestWithZone>, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapter<TestWithZone>, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapter<TestWithZone>, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(GoogleTestFixtureAdapter<TestWithZone>, base_instantiation_type) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithZone>::destroy(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter<TestWithZone>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<TestWithZone>,
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithZone>::destroy(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter<TestWithZone>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<TestWithZone>,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter<TestWithZone>, base_instantiation_type))
                        as *mut rt::c_void,
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithZone>::set_up(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter<TestWithZone>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<TestWithZone>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithZone>::tear_down(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter<TestWithZone>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<TestWithZone>,
                )
            },
        },
    },
));

pub static GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_ZONE_VTT: rt::Const<[*const rt::Table; 2]> = rt::Const::new([
    rt::table!(GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_ZONE_VTABLE),
    rt::table!(GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_ZONE_VTABLE, 1),
]);

pub static GOOGLE_TEST_FIXTURE_ADAPTER_SIMPLIFIED_LOWERING_TEST_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable<SimplifiedLoweringTest>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(GoogleTestFixtureAdapter<SimplifiedLoweringTest>, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<SimplifiedLoweringTest> {
            destroy: GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::destroy,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::set_up,
            tear_down: GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::tear_down,
            test_body: GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<SimplifiedLoweringTest>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<SimplifiedLoweringTest>,
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<SimplifiedLoweringTest>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<SimplifiedLoweringTest>,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<SimplifiedLoweringTest>, base_instantiation_type))
                        as *mut rt::c_void,
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::set_up(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<SimplifiedLoweringTest>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<SimplifiedLoweringTest>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::tear_down(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<SimplifiedLoweringTest>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<SimplifiedLoweringTest>,
                )
            },
        },
    },
));

pub static GOOGLE_TEST_FIXTURE_ADAPTER_SIMPLIFIED_LOWERING_TEST_VTT: rt::Const<[*const rt::Table; 2]> =
    rt::Const::new([
        rt::table!(GOOGLE_TEST_FIXTURE_ADAPTER_SIMPLIFIED_LOWERING_TEST_VTABLE),
        rt::table!(GOOGLE_TEST_FIXTURE_ADAPTER_SIMPLIFIED_LOWERING_TEST_VTABLE, 1),
    ]);

rt::forward!(GoogleTestFixtureAdapter<ModuleGraphTest> as SetUp: set_up(this: *mut Self) = GoogleTestFixtureAdapter::<ModuleGraphTest>::set_up);
rt::forward!(GoogleTestFixtureAdapter<TestWithContext> as SetUp: set_up(this: *mut Self) = GoogleTestFixtureAdapter::<TestWithContext>::set_up);
rt::forward!(GoogleTestFixtureAdapter<TestWithPlatform> as SetUp: set_up(this: *mut Self) = GoogleTestFixtureAdapter::<TestWithPlatform>::set_up);
rt::forward!(GoogleTestFixtureAdapter<TestWithNativeContext> as SetUp: set_up(this: *mut Self) = GoogleTestFixtureAdapter::<TestWithNativeContext>::set_up);
rt::forward!(GoogleTestFixtureAdapter<TestWithZone> as SetUp: set_up(this: *mut Self) = GoogleTestFixtureAdapter::<TestWithZone>::set_up);
rt::forward!(GoogleTestFixtureAdapter<SimplifiedLoweringTest> as SetUp: set_up(this: *mut Self) = GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::set_up);
rt::forward!(GoogleTestFixtureAdapter<ModuleGraphTest> as TearDown: tear_down(this: *mut Self) = GoogleTestFixtureAdapter::<ModuleGraphTest>::tear_down);
rt::forward!(GoogleTestFixtureAdapter<TestWithContext> as TearDown: tear_down(this: *mut Self) = GoogleTestFixtureAdapter::<TestWithContext>::tear_down);
rt::forward!(GoogleTestFixtureAdapter<TestWithPlatform> as TearDown: tear_down(this: *mut Self) = GoogleTestFixtureAdapter::<TestWithPlatform>::tear_down);
rt::forward!(GoogleTestFixtureAdapter<TestWithNativeContext> as TearDown: tear_down(this: *mut Self) = GoogleTestFixtureAdapter::<TestWithNativeContext>::tear_down);
rt::forward!(GoogleTestFixtureAdapter<TestWithZone> as TearDown: tear_down(this: *mut Self) = GoogleTestFixtureAdapter::<TestWithZone>::tear_down);
rt::forward!(GoogleTestFixtureAdapter<SimplifiedLoweringTest> as TearDown: tear_down(this: *mut Self) = GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::tear_down);
