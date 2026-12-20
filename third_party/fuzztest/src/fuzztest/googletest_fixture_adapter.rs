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
use crate::test_::unittests::test_utils::{
    TestWithIsolate, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin, WithZoneMixin,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixture_vtable};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, Test_Setup_should_be_spelled_SetUp};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFixtureAdapter_ModuleGraphTest_a649 {
    pub base_ModuleGraphTest: ModuleGraphTest,
    pub base_PerFuzzTestFixture: PerFuzzTestFixture,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFixtureAdapter_vtable<Fixture, T> {
    pub destroy: unsafe fn(*mut T),
    pub delete: unsafe fn(*mut T),
    pub SetUp: unsafe fn(*mut T),
    pub TearDown: unsafe fn(*mut T),
    pub TestBody: unsafe fn(*mut T),
    pub Setup: unsafe fn(*mut T) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<Fixture>,
}

pub static GoogleTestFixtureAdapter_ModuleGraphTest_a649_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapter_vtable<ModuleGraphTest, GoogleTestFixtureAdapter_ModuleGraphTest_a649>, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(GoogleTestFixtureAdapter_ModuleGraphTest_a649, base_PerFuzzTestFixture) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapter_vtable::<ModuleGraphTest, GoogleTestFixtureAdapter_ModuleGraphTest_a649> {
            destroy: GoogleTestFixtureAdapter_ModuleGraphTest_a649::dtor,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_ModuleGraphTest_a649::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: GoogleTestFixtureAdapter_ModuleGraphTest_a649::SetUp,
            TearDown: GoogleTestFixtureAdapter_ModuleGraphTest_a649::TearDown,
            TestBody: GoogleTestFixtureAdapter_ModuleGraphTest_a649::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(GoogleTestFixtureAdapter_ModuleGraphTest_a649, base_PerFuzzTestFixture) as isize),
            -(offset_of!(GoogleTestFixtureAdapter_ModuleGraphTest_a649, base_PerFuzzTestFixture) as isize),
            -(offset_of!(GoogleTestFixtureAdapter_ModuleGraphTest_a649, base_PerFuzzTestFixture) as isize),
        ],
        offset_to_top: -(offset_of!(GoogleTestFixtureAdapter_ModuleGraphTest_a649, base_PerFuzzTestFixture) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter_ModuleGraphTest_a649::dtor(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter_ModuleGraphTest_a649, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_ModuleGraphTest_a649,
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_ModuleGraphTest_a649::dtor(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter_ModuleGraphTest_a649, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_ModuleGraphTest_a649,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter_ModuleGraphTest_a649, base_PerFuzzTestFixture))
                        as *mut rt::c_void,
                );
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_ModuleGraphTest_a649::SetUp(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter_ModuleGraphTest_a649, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_ModuleGraphTest_a649,
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_ModuleGraphTest_a649::TearDown(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter_ModuleGraphTest_a649, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_ModuleGraphTest_a649,
                )
            },
        },
    },
));

pub static GoogleTestFixtureAdapter_ModuleGraphTest_a649_VTT: rt::Const<[*const rt::Table; 2]> = rt::Const::new([
    &raw const GoogleTestFixtureAdapter_ModuleGraphTest_a649_VTABLE.0.0.slots as *const rt::Table,
    &raw const GoogleTestFixtureAdapter_ModuleGraphTest_a649_VTABLE.0.1.slots as *const rt::Table,
]);

impl GoogleTestFixtureAdapter_ModuleGraphTest_a649 {
    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        ModuleGraphTest::ctor(this as *mut ModuleGraphTest);
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, GoogleTestFixtureAdapter_ModuleGraphTest_a649_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::dtor(
            (this as *mut u8).add(offset_of!(Self, base_PerFuzzTestFixture)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        ModuleGraphTest::dtor(this as *mut ModuleGraphTest);
    }

    #[inline]
    pub unsafe fn SetUp(this: *mut Self) { Test::SetUp(this as *mut Test); }

    #[inline]
    pub unsafe fn TearDown(this: *mut Self) { Test::TearDown(this as *mut Test); }

    #[inline]
    pub unsafe fn SetUpTestSuite() {}

    #[inline]
    pub unsafe fn TearDownTestSuite() {}

    #[inline]
    pub unsafe fn TestBody(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFixtureAdapter_TestWithContext_c75b {
    pub base_TestWithContext: WithContextMixin<TestWithIsolate>,
    pub base_PerFuzzTestFixture: PerFuzzTestFixture,
}

pub type GoogleTestFixtureAdapter_TestWithContext_c75b_vtable =
    GoogleTestFixtureAdapter_vtable<WithContextMixin<TestWithIsolate>, GoogleTestFixtureAdapter_TestWithContext_c75b>;

pub static GoogleTestFixtureAdapter_TestWithContext_c75b_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapter_TestWithContext_c75b_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(GoogleTestFixtureAdapter_TestWithContext_c75b, base_PerFuzzTestFixture) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapter_TestWithContext_c75b_vtable {
            destroy: GoogleTestFixtureAdapter_TestWithContext_c75b::dtor,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp,
            TearDown: GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown,
            TestBody: GoogleTestFixtureAdapter_TestWithContext_c75b::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(GoogleTestFixtureAdapter_TestWithContext_c75b, base_PerFuzzTestFixture) as isize),
            -(offset_of!(GoogleTestFixtureAdapter_TestWithContext_c75b, base_PerFuzzTestFixture) as isize),
            -(offset_of!(GoogleTestFixtureAdapter_TestWithContext_c75b, base_PerFuzzTestFixture) as isize),
        ],
        offset_to_top: -(offset_of!(GoogleTestFixtureAdapter_TestWithContext_c75b, base_PerFuzzTestFixture) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::dtor(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter_TestWithContext_c75b, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_TestWithContext_c75b,
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::dtor(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter_TestWithContext_c75b, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_TestWithContext_c75b,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter_TestWithContext_c75b, base_PerFuzzTestFixture))
                        as *mut rt::c_void,
                );
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter_TestWithContext_c75b, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_TestWithContext_c75b,
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter_TestWithContext_c75b, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_TestWithContext_c75b,
                )
            },
        },
    },
));

pub static GoogleTestFixtureAdapter_TestWithContext_c75b_VTT: rt::Const<[*const rt::Table; 2]> = rt::Const::new([
    &raw const GoogleTestFixtureAdapter_TestWithContext_c75b_VTABLE.0.0.slots as *const rt::Table,
    &raw const GoogleTestFixtureAdapter_TestWithContext_c75b_VTABLE.0.1.slots as *const rt::Table,
]);

impl GoogleTestFixtureAdapter_TestWithContext_c75b {
    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        WithContextMixin::<TestWithIsolate>::v8_ctor_6507f(this as *mut WithContextMixin<TestWithIsolate>);
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, GoogleTestFixtureAdapter_TestWithContext_c75b_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::dtor(
            (this as *mut u8).add(offset_of!(Self, base_PerFuzzTestFixture)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        WithContextMixin::<TestWithIsolate>::v8_dtor_59c8f(this as *mut WithContextMixin<TestWithIsolate>);
    }

    #[inline]
    pub unsafe fn SetUp(this: *mut Self) { Test::SetUp(this as *mut Test); }

    #[inline]
    pub unsafe fn TearDown(this: *mut Self) { Test::TearDown(this as *mut Test); }

    #[inline]
    pub unsafe fn SetUpTestSuite() {}

    #[inline]
    pub unsafe fn TearDownTestSuite() {}

    #[inline]
    pub unsafe fn TestBody(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFixtureAdapter_TestWithPlatform_a22b {
    pub base_TestWithPlatform: WithDefaultPlatformMixin<Test>,
    pub base_PerFuzzTestFixture: PerFuzzTestFixture,
}

pub type GoogleTestFixtureAdapter_TestWithPlatform_a22b_vtable =
    GoogleTestFixtureAdapter_vtable<WithDefaultPlatformMixin<Test>, GoogleTestFixtureAdapter_TestWithPlatform_a22b>;

pub static GoogleTestFixtureAdapter_TestWithPlatform_a22b_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapter_TestWithPlatform_a22b_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(GoogleTestFixtureAdapter_TestWithPlatform_a22b, base_PerFuzzTestFixture) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapter_TestWithPlatform_a22b_vtable {
            destroy: GoogleTestFixtureAdapter_TestWithPlatform_a22b::dtor,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithPlatform_a22b::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: GoogleTestFixtureAdapter_TestWithPlatform_a22b::SetUp,
            TearDown: GoogleTestFixtureAdapter_TestWithPlatform_a22b::TearDown,
            TestBody: GoogleTestFixtureAdapter_TestWithPlatform_a22b::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(GoogleTestFixtureAdapter_TestWithPlatform_a22b, base_PerFuzzTestFixture) as isize),
            -(offset_of!(GoogleTestFixtureAdapter_TestWithPlatform_a22b, base_PerFuzzTestFixture) as isize),
            -(offset_of!(GoogleTestFixtureAdapter_TestWithPlatform_a22b, base_PerFuzzTestFixture) as isize),
        ],
        offset_to_top: -(offset_of!(GoogleTestFixtureAdapter_TestWithPlatform_a22b, base_PerFuzzTestFixture) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithPlatform_a22b::dtor(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter_TestWithPlatform_a22b, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_TestWithPlatform_a22b,
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithPlatform_a22b::dtor(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter_TestWithPlatform_a22b, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_TestWithPlatform_a22b,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter_TestWithPlatform_a22b, base_PerFuzzTestFixture))
                        as *mut rt::c_void,
                );
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithPlatform_a22b::SetUp(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter_TestWithPlatform_a22b, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_TestWithPlatform_a22b,
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithPlatform_a22b::TearDown(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter_TestWithPlatform_a22b, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_TestWithPlatform_a22b,
                )
            },
        },
    },
));

pub static GoogleTestFixtureAdapter_TestWithPlatform_a22b_VTT: rt::Const<[*const rt::Table; 2]> = rt::Const::new([
    &raw const GoogleTestFixtureAdapter_TestWithPlatform_a22b_VTABLE.0.0.slots as *const rt::Table,
    &raw const GoogleTestFixtureAdapter_TestWithPlatform_a22b_VTABLE.0.1.slots as *const rt::Table,
]);

impl GoogleTestFixtureAdapter_TestWithPlatform_a22b {
    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base_TestWithPlatform.base.vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, GoogleTestFixtureAdapter_TestWithPlatform_a22b_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::dtor(
            (this as *mut u8).add(offset_of!(Self, base_PerFuzzTestFixture)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }

    #[inline]
    pub unsafe fn SetUp(this: *mut Self) { Test::SetUp(this as *mut Test); }

    #[inline]
    pub unsafe fn TearDown(this: *mut Self) { Test::TearDown(this as *mut Test); }

    #[inline]
    pub unsafe fn SetUpTestSuite() {}

    #[inline]
    pub unsafe fn TearDownTestSuite() {}

    #[inline]
    pub unsafe fn TestBody(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFixtureAdapter_14c1 {
    pub base_TestWithNativeContext: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
    pub base_PerFuzzTestFixture: PerFuzzTestFixture,
}

pub type GoogleTestFixtureAdapter_14c1_vtable = GoogleTestFixtureAdapter_vtable<
    WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
    GoogleTestFixtureAdapter_14c1,
>;

pub static GoogleTestFixtureAdapter_14c1_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapter_14c1_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(GoogleTestFixtureAdapter_14c1, base_PerFuzzTestFixture) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapter_14c1_vtable {
            destroy: GoogleTestFixtureAdapter_14c1::dtor,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_14c1::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: GoogleTestFixtureAdapter_14c1::SetUp,
            TearDown: GoogleTestFixtureAdapter_14c1::TearDown,
            TestBody: GoogleTestFixtureAdapter_14c1::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(GoogleTestFixtureAdapter_14c1, base_PerFuzzTestFixture) as isize),
            -(offset_of!(GoogleTestFixtureAdapter_14c1, base_PerFuzzTestFixture) as isize),
            -(offset_of!(GoogleTestFixtureAdapter_14c1, base_PerFuzzTestFixture) as isize),
        ],
        offset_to_top: -(offset_of!(GoogleTestFixtureAdapter_14c1, base_PerFuzzTestFixture) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter_14c1::dtor(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter_14c1, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_14c1,
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_14c1::dtor(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter_14c1, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_14c1,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter_14c1, base_PerFuzzTestFixture))
                        as *mut rt::c_void,
                );
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_14c1::SetUp(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter_14c1, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_14c1,
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_14c1::TearDown(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter_14c1, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_14c1,
                )
            },
        },
    },
));

pub static GoogleTestFixtureAdapter_14c1_VTT: rt::Const<[*const rt::Table; 2]> = rt::Const::new([
    &raw const GoogleTestFixtureAdapter_14c1_VTABLE.0.0.slots as *const rt::Table,
    &raw const GoogleTestFixtureAdapter_14c1_VTABLE.0.1.slots as *const rt::Table,
]);

impl GoogleTestFixtureAdapter_14c1 {
    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, GoogleTestFixtureAdapter_14c1_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::dtor(
            (this as *mut u8).add(offset_of!(Self, base_PerFuzzTestFixture)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }

    #[inline]
    pub unsafe fn SetUp(this: *mut Self) { Test::SetUp(this as *mut Test); }

    #[inline]
    pub unsafe fn TearDown(this: *mut Self) { Test::TearDown(this as *mut Test); }

    #[inline]
    pub unsafe fn SetUpTestSuite() {}

    #[inline]
    pub unsafe fn TearDownTestSuite() {}

    #[inline]
    pub unsafe fn TestBody(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture {
    pub base_TestWithZone: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
    pub base_PerFuzzTestFixture: PerFuzzTestFixture,
}

pub type GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture_vtable = GoogleTestFixtureAdapter_vtable<
    WithZoneMixin<WithDefaultPlatformMixin<Test>>,
    GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture,
>;

pub static GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [
            offset_of!(GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture, base_PerFuzzTestFixture) as isize
        ],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture_vtable {
            destroy: GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::dtor,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::SetUp,
            TearDown: GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::TearDown,
            TestBody: GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture, base_PerFuzzTestFixture) as isize),
            -(offset_of!(GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture, base_PerFuzzTestFixture) as isize),
            -(offset_of!(GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture, base_PerFuzzTestFixture) as isize),
        ],
        offset_to_top: -(offset_of!(GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture, base_PerFuzzTestFixture)
            as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::dtor(
                    (p0 as *mut u8).sub(offset_of!(
                        GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture,
                        base_PerFuzzTestFixture
                    )) as *mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture,
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::dtor(
                    (p0 as *mut u8).sub(offset_of!(
                        GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture,
                        base_PerFuzzTestFixture
                    )) as *mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(
                        GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture,
                        base_PerFuzzTestFixture
                    )) as *mut rt::c_void,
                );
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::SetUp(
                    (p0 as *mut u8).sub(offset_of!(
                        GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture,
                        base_PerFuzzTestFixture
                    )) as *mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture,
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::TearDown(
                    (p0 as *mut u8).sub(offset_of!(
                        GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture,
                        base_PerFuzzTestFixture
                    )) as *mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture,
                )
            },
        },
    },
));

pub static GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture_VTT: rt::Const<[*const rt::Table; 2]> =
    rt::Const::new([
        &raw const GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture_VTABLE.0.0.slots as *const rt::Table,
        &raw const GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture_VTABLE.0.1.slots as *const rt::Table,
    ]);

impl GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture {
    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(
            this,
            GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture_VTT.p() as *const *const rt::Table,
        );
        PerFuzzTestFixture::dtor(
            (this as *mut u8).add(offset_of!(Self, base_PerFuzzTestFixture)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }

    #[inline]
    pub unsafe fn SetUp(this: *mut Self) { Test::SetUp(this as *mut Test); }

    #[inline]
    pub unsafe fn TearDown(this: *mut Self) { Test::TearDown(this as *mut Test); }

    #[inline]
    pub unsafe fn SetUpTestSuite() {}

    #[inline]
    pub unsafe fn TearDownTestSuite() {}

    #[inline]
    pub unsafe fn TestBody(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFixtureAdapter_4459 {
    pub base_SimplifiedLoweringTest: SimplifiedLoweringTest,
    pub base_PerFuzzTestFixture: PerFuzzTestFixture,
}

pub static GoogleTestFixtureAdapter_4459_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapter_vtable<SimplifiedLoweringTest, GoogleTestFixtureAdapter_4459>, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(GoogleTestFixtureAdapter_4459, base_PerFuzzTestFixture) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapter_vtable::<SimplifiedLoweringTest, GoogleTestFixtureAdapter_4459> {
            destroy: GoogleTestFixtureAdapter_4459::dtor,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_4459::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: GoogleTestFixtureAdapter_4459::SetUp,
            TearDown: GoogleTestFixtureAdapter_4459::TearDown,
            TestBody: GoogleTestFixtureAdapter_4459::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(GoogleTestFixtureAdapter_4459, base_PerFuzzTestFixture) as isize),
            -(offset_of!(GoogleTestFixtureAdapter_4459, base_PerFuzzTestFixture) as isize),
            -(offset_of!(GoogleTestFixtureAdapter_4459, base_PerFuzzTestFixture) as isize),
        ],
        offset_to_top: -(offset_of!(GoogleTestFixtureAdapter_4459, base_PerFuzzTestFixture) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter_4459::dtor(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter_4459, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_4459,
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_4459::dtor(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter_4459, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_4459,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter_4459, base_PerFuzzTestFixture))
                        as *mut rt::c_void,
                );
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_4459::SetUp(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter_4459, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_4459,
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_4459::TearDown(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter_4459, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_4459,
                )
            },
        },
    },
));

pub static GoogleTestFixtureAdapter_4459_VTT: rt::Const<[*const rt::Table; 2]> = rt::Const::new([
    &raw const GoogleTestFixtureAdapter_4459_VTABLE.0.0.slots as *const rt::Table,
    &raw const GoogleTestFixtureAdapter_4459_VTABLE.0.1.slots as *const rt::Table,
]);

impl GoogleTestFixtureAdapter_4459 {
    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        SimplifiedLoweringTest::ctor(this as *mut SimplifiedLoweringTest, 1);
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, GoogleTestFixtureAdapter_4459_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::dtor(
            (this as *mut u8).add(offset_of!(Self, base_PerFuzzTestFixture)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        SimplifiedLoweringTest::dtor(this as *mut SimplifiedLoweringTest);
    }

    #[inline]
    pub unsafe fn SetUp(this: *mut Self) { Test::SetUp(this as *mut Test); }

    #[inline]
    pub unsafe fn TearDown(this: *mut Self) { Test::TearDown(this as *mut Test); }

    #[inline]
    pub unsafe fn SetUpTestSuite() {}

    #[inline]
    pub unsafe fn TearDownTestSuite() {}

    #[inline]
    pub unsafe fn TestBody(this: *mut Self) {}
}
