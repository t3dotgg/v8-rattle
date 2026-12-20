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

use crate::experimental::fuzztests::modules_fuzztest::{Construct_2, Destroy_2, ModuleGraphTest};
use crate::test_::unittests::compiler::simplified_lowering_unittest::SimplifiedLoweringTest;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithDefaultPlatformMixinVtable, WithInternalIsolateMixinTestWithContext,
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable, WithZoneMixin,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixtureVtable};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestSetupShouldBeSpelledSetUp};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFixtureAdapterVtable<Fixture> {
    pub base_fixture: Fixture,
    pub base_instantiation_type: PerFuzzTestFixture,
}

impl<Fixture: Copy> GoogleTestFixtureAdapterVtable<Fixture> {
    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table)
    where
        Fixture: Construct_2,
    {
        <Fixture as Construct_2>::construct(this as *mut Fixture);
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(1);
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table)
    where
        Fixture: Destroy_2,
    {
        <Fixture as Destroy_2>::destroy(this as *mut Fixture);
    }
}

impl GoogleTestFixtureAdapterVtable<ModuleGraphTest> {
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

pub type GoogleTestFixtureAdapterTestWithContext = GoogleTestFixtureAdapterVtable<
    WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
>;

impl GoogleTestFixtureAdapterTestWithContext {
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

impl GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>> {
    #[inline]
    pub unsafe fn construct_base_test_with_platform(this: *mut Self, vtt: *const *const rt::Table) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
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

impl GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext> {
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

pub type GoogleTestFixtureAdapterTestWithZone =
    GoogleTestFixtureAdapterVtable<WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>>;

impl GoogleTestFixtureAdapterTestWithZone {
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

impl GoogleTestFixtureAdapterVtable<SimplifiedLoweringTest> {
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
pub struct GoogleTestFixtureAdapterVtable_2<Fixture> {
    pub destroy: unsafe fn(*mut GoogleTestFixtureAdapterVtable<Fixture>),
    pub delete: unsafe fn(*mut GoogleTestFixtureAdapterVtable<Fixture>),
    pub set_up: unsafe fn(*mut GoogleTestFixtureAdapterVtable<Fixture>),
    pub tear_down: unsafe fn(*mut GoogleTestFixtureAdapterVtable<Fixture>),
    pub test_body: unsafe fn(*mut GoogleTestFixtureAdapterVtable<Fixture>),
    pub setup: unsafe fn(*mut GoogleTestFixtureAdapterVtable<Fixture>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GOOGLE_TEST_FIXTURE_ADAPTER_MODULE_GRAPH_TEST_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable_2<ModuleGraphTest>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(GoogleTestFixtureAdapterVtable<ModuleGraphTest>, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapterVtable_2::<ModuleGraphTest> {
            destroy: GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::destroy,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::set_up,
            tear_down: GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::tear_down,
            test_body: GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(GoogleTestFixtureAdapterVtable<ModuleGraphTest>, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapterVtable<ModuleGraphTest>, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapterVtable<ModuleGraphTest>, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(GoogleTestFixtureAdapterVtable<ModuleGraphTest>, base_instantiation_type) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapterVtable<ModuleGraphTest>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapterVtable<ModuleGraphTest>,
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapterVtable<ModuleGraphTest>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapterVtable<ModuleGraphTest>,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapterVtable<ModuleGraphTest>, base_instantiation_type))
                        as *mut rt::c_void,
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::set_up(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapterVtable<ModuleGraphTest>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapterVtable<ModuleGraphTest>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::tear_down(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapterVtable<ModuleGraphTest>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapterVtable<ModuleGraphTest>,
                )
            },
        },
    },
));

pub static GOOGLE_TEST_FIXTURE_ADAPTER_MODULE_GRAPH_TEST_VTT: rt::Const<[*const rt::Table; 2]> = rt::Const::new([
    &raw const GOOGLE_TEST_FIXTURE_ADAPTER_MODULE_GRAPH_TEST_VTABLE.0.0.slots as *const rt::Table,
    &raw const GOOGLE_TEST_FIXTURE_ADAPTER_MODULE_GRAPH_TEST_VTABLE.0.1.slots as *const rt::Table,
]);

pub type GoogleTestFixtureAdapterVtableTestWithContext = GoogleTestFixtureAdapterVtable_2<
    WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
>;

pub static GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_CONTEXT_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtableTestWithContext, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(GoogleTestFixtureAdapterTestWithContext, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapterVtableTestWithContext {
            destroy: GoogleTestFixtureAdapterTestWithContext::destroy,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: GoogleTestFixtureAdapterTestWithContext::set_up,
            tear_down: GoogleTestFixtureAdapterTestWithContext::tear_down,
            test_body: GoogleTestFixtureAdapterTestWithContext::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(GoogleTestFixtureAdapterTestWithContext, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapterTestWithContext, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapterTestWithContext, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(GoogleTestFixtureAdapterTestWithContext, base_instantiation_type) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::destroy(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapterTestWithContext, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapterTestWithContext,
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::destroy(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapterTestWithContext, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapterTestWithContext,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapterTestWithContext, base_instantiation_type))
                        as *mut rt::c_void,
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::set_up(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapterTestWithContext, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapterTestWithContext,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::tear_down(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapterTestWithContext, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapterTestWithContext,
                )
            },
        },
    },
));

pub static GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_CONTEXT_VTT: rt::Const<[*const rt::Table; 2]> = rt::Const::new([
    &raw const GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_CONTEXT_VTABLE.0.0.slots as *const rt::Table,
    &raw const GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_CONTEXT_VTABLE.0.1.slots as *const rt::Table,
]);

pub static GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_PLATFORM_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable_2<WithDefaultPlatformMixinVtable<Test>>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(
            GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>,
            base_instantiation_type
        ) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapterVtable_2::<WithDefaultPlatformMixinVtable<Test>> {
            destroy: GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::destroy,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::set_up,
            tear_down: GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::tear_down,
            test_body: GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>, base_instantiation_type)
                as isize),
            -(offset_of!(GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>, base_instantiation_type)
                as isize),
            -(offset_of!(GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>, base_instantiation_type)
                as isize),
        ],
        offset_to_top: -(offset_of!(
            GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>,
            base_instantiation_type
        ) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>,
                        base_instantiation_type
                    ),
                )
                    as *mut GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>)
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>,
                        base_instantiation_type
                    ),
                )
                    as *mut GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>,
                    base_instantiation_type
                )) as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::set_up((p0 as *mut u8).sub(
                    offset_of!(
                        GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>,
                        base_instantiation_type
                    ),
                )
                    as *mut GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>)
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::tear_down((p0 as *mut u8).sub(
                    offset_of!(
                        GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>,
                        base_instantiation_type
                    ),
                )
                    as *mut GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>)
            },
        },
    },
));

pub static GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_PLATFORM_VTT: rt::Const<[*const rt::Table; 2]> = rt::Const::new([
    &raw const GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_PLATFORM_VTABLE.0.0.slots as *const rt::Table,
    &raw const GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_PLATFORM_VTABLE.0.1.slots as *const rt::Table,
]);

pub static GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_NATIVE_CONTEXT_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable_2<WithInternalIsolateMixinTestWithContext>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(
            GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
            base_instantiation_type
        ) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapterVtable_2::<WithInternalIsolateMixinTestWithContext> {
            destroy: GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::destroy,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::set_up,
            tear_down: GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::tear_down,
            test_body: GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(
                GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                base_instantiation_type
            ) as isize),
            -(offset_of!(
                GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                base_instantiation_type
            ) as isize),
            -(offset_of!(
                GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                base_instantiation_type
            ) as isize),
        ],
        offset_to_top: -(offset_of!(
            GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
            base_instantiation_type
        ) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                        base_instantiation_type
                    ),
                )
                    as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>)
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::destroy(
                    (p0 as *mut u8).sub(offset_of!(
                        GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                        base_instantiation_type
                    ))
                        as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                );
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                    base_instantiation_type
                )) as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::set_up((p0 as *mut u8).sub(
                    offset_of!(
                        GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                        base_instantiation_type
                    ),
                )
                    as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>)
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::tear_down(
                    (p0 as *mut u8).sub(offset_of!(
                        GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                        base_instantiation_type
                    ))
                        as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                )
            },
        },
    },
));

pub static GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_NATIVE_CONTEXT_VTT: rt::Const<[*const rt::Table; 2]> =
    rt::Const::new([
        &raw const GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_NATIVE_CONTEXT_VTABLE.0.0.slots as *const rt::Table,
        &raw const GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_NATIVE_CONTEXT_VTABLE.0.1.slots as *const rt::Table,
    ]);

pub type GoogleTestFixtureAdapterVtableTestWithZone =
    GoogleTestFixtureAdapterVtable_2<WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>>;

pub static GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_ZONE_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtableTestWithZone, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(GoogleTestFixtureAdapterTestWithZone, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapterVtableTestWithZone {
            destroy: GoogleTestFixtureAdapterTestWithZone::destroy,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithZone::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: GoogleTestFixtureAdapterTestWithZone::set_up,
            tear_down: GoogleTestFixtureAdapterTestWithZone::tear_down,
            test_body: GoogleTestFixtureAdapterTestWithZone::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(GoogleTestFixtureAdapterTestWithZone, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapterTestWithZone, base_instantiation_type) as isize),
            -(offset_of!(GoogleTestFixtureAdapterTestWithZone, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(GoogleTestFixtureAdapterTestWithZone, base_instantiation_type) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithZone::destroy(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapterTestWithZone, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapterTestWithZone,
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithZone::destroy(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapterTestWithZone, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapterTestWithZone,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapterTestWithZone, base_instantiation_type))
                        as *mut rt::c_void,
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithZone::set_up(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapterTestWithZone, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapterTestWithZone,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithZone::tear_down(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapterTestWithZone, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapterTestWithZone,
                )
            },
        },
    },
));

pub static GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_ZONE_VTT: rt::Const<[*const rt::Table; 2]> = rt::Const::new([
    &raw const GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_ZONE_VTABLE.0.0.slots as *const rt::Table,
    &raw const GOOGLE_TEST_FIXTURE_ADAPTER_TEST_WITH_ZONE_VTABLE.0.1.slots as *const rt::Table,
]);

pub static GOOGLE_TEST_FIXTURE_ADAPTER_SIMPLIFIED_LOWERING_TEST_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable_2<SimplifiedLoweringTest>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [
                offset_of!(GoogleTestFixtureAdapterVtable<SimplifiedLoweringTest>, base_instantiation_type) as isize
            ],
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: GoogleTestFixtureAdapterVtable_2::<SimplifiedLoweringTest> {
                destroy: GoogleTestFixtureAdapterVtable::<SimplifiedLoweringTest>::destroy,
                delete: |p0| unsafe {
                    GoogleTestFixtureAdapterVtable::<SimplifiedLoweringTest>::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                set_up: GoogleTestFixtureAdapterVtable::<SimplifiedLoweringTest>::set_up,
                tear_down: GoogleTestFixtureAdapterVtable::<SimplifiedLoweringTest>::tear_down,
                test_body: GoogleTestFixtureAdapterVtable::<SimplifiedLoweringTest>::test_body,
                setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            },
        },
        rt::VTableOf {
            offsets: [
                -(offset_of!(GoogleTestFixtureAdapterVtable<SimplifiedLoweringTest>, base_instantiation_type) as isize),
                -(offset_of!(GoogleTestFixtureAdapterVtable<SimplifiedLoweringTest>, base_instantiation_type) as isize),
                -(offset_of!(GoogleTestFixtureAdapterVtable<SimplifiedLoweringTest>, base_instantiation_type) as isize),
            ],
            offset_to_top: -(offset_of!(GoogleTestFixtureAdapterVtable<SimplifiedLoweringTest>, base_instantiation_type)
                as isize),
            type_info: std::ptr::null(),
            slots: PerFuzzTestFixtureVtable {
                destroy: |p0| unsafe {
                    GoogleTestFixtureAdapterVtable::<SimplifiedLoweringTest>::destroy((p0 as *mut u8).sub(offset_of!(
                        GoogleTestFixtureAdapterVtable<SimplifiedLoweringTest>,
                        base_instantiation_type
                    ))
                        as *mut GoogleTestFixtureAdapterVtable<SimplifiedLoweringTest>)
                },
                delete: |p0| unsafe {
                    GoogleTestFixtureAdapterVtable::<SimplifiedLoweringTest>::destroy((p0 as *mut u8).sub(offset_of!(
                        GoogleTestFixtureAdapterVtable<SimplifiedLoweringTest>,
                        base_instantiation_type
                    ))
                        as *mut GoogleTestFixtureAdapterVtable<SimplifiedLoweringTest>);
                    rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                        GoogleTestFixtureAdapterVtable<SimplifiedLoweringTest>,
                        base_instantiation_type
                    )) as *mut rt::c_void);
                },
                set_up: |p0| unsafe {
                    GoogleTestFixtureAdapterVtable::<SimplifiedLoweringTest>::set_up((p0 as *mut u8).sub(offset_of!(
                        GoogleTestFixtureAdapterVtable<SimplifiedLoweringTest>,
                        base_instantiation_type
                    ))
                        as *mut GoogleTestFixtureAdapterVtable<SimplifiedLoweringTest>)
                },
                tear_down: |p0| unsafe {
                    GoogleTestFixtureAdapterVtable::<SimplifiedLoweringTest>::tear_down((p0 as *mut u8).sub(offset_of!(
                        GoogleTestFixtureAdapterVtable<SimplifiedLoweringTest>,
                        base_instantiation_type
                    ))
                        as *mut GoogleTestFixtureAdapterVtable<SimplifiedLoweringTest>)
                },
            },
        },
    ));

pub static GOOGLE_TEST_FIXTURE_ADAPTER_SIMPLIFIED_LOWERING_TEST_VTT: rt::Const<[*const rt::Table; 2]> =
    rt::Const::new([
        &raw const GOOGLE_TEST_FIXTURE_ADAPTER_SIMPLIFIED_LOWERING_TEST_VTABLE.0.0.slots as *const rt::Table,
        &raw const GOOGLE_TEST_FIXTURE_ADAPTER_SIMPLIFIED_LOWERING_TEST_VTABLE.0.1.slots as *const rt::Table,
    ]);
