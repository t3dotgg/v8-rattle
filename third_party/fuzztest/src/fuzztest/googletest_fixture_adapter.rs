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
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixture_vtable};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, Test_Setup_should_be_spelled_SetUp};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFixtureAdapter_ModuleGraphTest_a649 {
    pub base_ModuleGraphTest: ModuleGraphTest,
    pub base_PerFuzzTestFixture: PerFuzzTestFixture,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFixtureAdapter_ModuleGraphTest_a649_vtable {
    pub destroy: unsafe fn(*mut GoogleTestFixtureAdapter_ModuleGraphTest_a649),
    pub delete: unsafe fn(*mut GoogleTestFixtureAdapter_ModuleGraphTest_a649),
    pub SetUp: unsafe fn(*mut GoogleTestFixtureAdapter_ModuleGraphTest_a649),
    pub TearDown: unsafe fn(*mut GoogleTestFixtureAdapter_ModuleGraphTest_a649),
    pub TestBody: unsafe fn(*mut GoogleTestFixtureAdapter_ModuleGraphTest_a649),
    pub Setup: unsafe fn(*mut GoogleTestFixtureAdapter_ModuleGraphTest_a649) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GoogleTestFixtureAdapter_ModuleGraphTest_a649_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapter_ModuleGraphTest_a649_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [2360],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapter_ModuleGraphTest_a649_vtable {
            destroy: GoogleTestFixtureAdapter_ModuleGraphTest_a649::dtor,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_ModuleGraphTest_a649::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: GoogleTestFixtureAdapter_ModuleGraphTest_a649::SetUp,
            TearDown: GoogleTestFixtureAdapter_ModuleGraphTest_a649::TearDown,
            TestBody: GoogleTestFixtureAdapter_ModuleGraphTest_a649::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [-2360, -2360, -2360],
        offset_to_top: -2360,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter_ModuleGraphTest_a649::dtor(
                    (p0 as *mut u8).sub(2360) as *mut GoogleTestFixtureAdapter_ModuleGraphTest_a649
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_ModuleGraphTest_a649::dtor(
                    (p0 as *mut u8).sub(2360) as *mut GoogleTestFixtureAdapter_ModuleGraphTest_a649
                );
                rt::operator_delete((p0 as *mut u8).sub(2360) as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_ModuleGraphTest_a649::SetUp(
                    (p0 as *mut u8).sub(2360) as *mut GoogleTestFixtureAdapter_ModuleGraphTest_a649
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_ModuleGraphTest_a649::TearDown(
                    (p0 as *mut u8).sub(2360) as *mut GoogleTestFixtureAdapter_ModuleGraphTest_a649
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
        PerFuzzTestFixture::dtor((this as *mut u8).add(2360) as *mut PerFuzzTestFixture);
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        ModuleGraphTest::dtor(this as *mut ModuleGraphTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFixtureAdapter_TestWithContext_c75b {
    pub base_TestWithContext: TestWithContext,
    pub base_PerFuzzTestFixture: PerFuzzTestFixture,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFixtureAdapter_TestWithContext_c75b_vtable {
    pub destroy: unsafe fn(*mut GoogleTestFixtureAdapter_TestWithContext_c75b),
    pub delete: unsafe fn(*mut GoogleTestFixtureAdapter_TestWithContext_c75b),
    pub SetUp: unsafe fn(*mut GoogleTestFixtureAdapter_TestWithContext_c75b),
    pub TearDown: unsafe fn(*mut GoogleTestFixtureAdapter_TestWithContext_c75b),
    pub TestBody: unsafe fn(*mut GoogleTestFixtureAdapter_TestWithContext_c75b),
    pub Setup: unsafe fn(*mut GoogleTestFixtureAdapter_TestWithContext_c75b) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GoogleTestFixtureAdapter_TestWithContext_c75b_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapter_TestWithContext_c75b_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [88],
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
        },
    },
    rt::VTableOf {
        offsets: [-88, -88, -88],
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::dtor(
                    (p0 as *mut u8).sub(88) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::dtor(
                    (p0 as *mut u8).sub(88) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                );
                rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(
                    (p0 as *mut u8).sub(88) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(
                    (p0 as *mut u8).sub(88) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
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
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, GoogleTestFixtureAdapter_TestWithContext_c75b_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::dtor((this as *mut u8).add(88) as *mut PerFuzzTestFixture);
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        TestWithContext::dtor(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFixtureAdapter_TestWithPlatform_a22b {
    pub base_TestWithPlatform: TestWithPlatform,
    pub base_PerFuzzTestFixture: PerFuzzTestFixture,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFixtureAdapter_TestWithPlatform_a22b_vtable {
    pub destroy: unsafe fn(*mut GoogleTestFixtureAdapter_TestWithPlatform_a22b),
    pub delete: unsafe fn(*mut GoogleTestFixtureAdapter_TestWithPlatform_a22b),
    pub SetUp: unsafe fn(*mut GoogleTestFixtureAdapter_TestWithPlatform_a22b),
    pub TearDown: unsafe fn(*mut GoogleTestFixtureAdapter_TestWithPlatform_a22b),
    pub TestBody: unsafe fn(*mut GoogleTestFixtureAdapter_TestWithPlatform_a22b),
    pub Setup:
        unsafe fn(*mut GoogleTestFixtureAdapter_TestWithPlatform_a22b) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GoogleTestFixtureAdapter_TestWithPlatform_a22b_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapter_TestWithPlatform_a22b_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [24],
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
        },
    },
    rt::VTableOf {
        offsets: [-24, -24, -24],
        offset_to_top: -24,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithPlatform_a22b::dtor(
                    (p0 as *mut u8).sub(24) as *mut GoogleTestFixtureAdapter_TestWithPlatform_a22b
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithPlatform_a22b::dtor(
                    (p0 as *mut u8).sub(24) as *mut GoogleTestFixtureAdapter_TestWithPlatform_a22b
                );
                rt::operator_delete((p0 as *mut u8).sub(24) as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithPlatform_a22b::SetUp(
                    (p0 as *mut u8).sub(24) as *mut GoogleTestFixtureAdapter_TestWithPlatform_a22b
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithPlatform_a22b::TearDown(
                    (p0 as *mut u8).sub(24) as *mut GoogleTestFixtureAdapter_TestWithPlatform_a22b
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
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base_TestWithPlatform.base.vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, GoogleTestFixtureAdapter_TestWithPlatform_a22b_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::dtor((this as *mut u8).add(24) as *mut PerFuzzTestFixture);
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        TestWithPlatform::dtor(this as *mut TestWithPlatform);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFixtureAdapter_14c1 {
    pub base_TestWithNativeContext: TestWithNativeContext,
    pub base_PerFuzzTestFixture: PerFuzzTestFixture,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFixtureAdapter_14c1_vtable {
    pub destroy: unsafe fn(*mut GoogleTestFixtureAdapter_14c1),
    pub delete: unsafe fn(*mut GoogleTestFixtureAdapter_14c1),
    pub SetUp: unsafe fn(*mut GoogleTestFixtureAdapter_14c1),
    pub TearDown: unsafe fn(*mut GoogleTestFixtureAdapter_14c1),
    pub TestBody: unsafe fn(*mut GoogleTestFixtureAdapter_14c1),
    pub Setup: unsafe fn(*mut GoogleTestFixtureAdapter_14c1) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GoogleTestFixtureAdapter_14c1_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapter_14c1_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [88],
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
        },
    },
    rt::VTableOf {
        offsets: [-88, -88, -88],
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter_14c1::dtor((p0 as *mut u8).sub(88) as *mut GoogleTestFixtureAdapter_14c1)
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_14c1::dtor((p0 as *mut u8).sub(88) as *mut GoogleTestFixtureAdapter_14c1);
                rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_14c1::SetUp((p0 as *mut u8).sub(88) as *mut GoogleTestFixtureAdapter_14c1)
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_14c1::TearDown((p0 as *mut u8).sub(88) as *mut GoogleTestFixtureAdapter_14c1)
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, GoogleTestFixtureAdapter_14c1_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::dtor((this as *mut u8).add(88) as *mut PerFuzzTestFixture);
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        TestWithNativeContext::dtor(this as *mut TestWithNativeContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture {
    pub base_TestWithZone: TestWithZone,
    pub base_PerFuzzTestFixture: PerFuzzTestFixture,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture_vtable {
    pub destroy: unsafe fn(*mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture),
    pub delete: unsafe fn(*mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture),
    pub SetUp: unsafe fn(*mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture),
    pub TearDown: unsafe fn(*mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture),
    pub TestBody: unsafe fn(*mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture),
    pub Setup: unsafe fn(
        *mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [120],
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
        },
    },
    rt::VTableOf {
        offsets: [-120, -120, -120],
        offset_to_top: -120,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::dtor(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::dtor(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture
                );
                rt::operator_delete((p0 as *mut u8).sub(120) as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::SetUp(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::TearDown(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture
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
        TestWithZone::ctor(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(
            this,
            GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture_VTT.p() as *const *const rt::Table,
        );
        PerFuzzTestFixture::dtor((this as *mut u8).add(120) as *mut PerFuzzTestFixture);
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        TestWithZone::dtor(this as *mut TestWithZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFixtureAdapter_4459 {
    pub base_SimplifiedLoweringTest: SimplifiedLoweringTest,
    pub base_PerFuzzTestFixture: PerFuzzTestFixture,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFixtureAdapter_4459_vtable {
    pub destroy: unsafe fn(*mut GoogleTestFixtureAdapter_4459),
    pub delete: unsafe fn(*mut GoogleTestFixtureAdapter_4459),
    pub SetUp: unsafe fn(*mut GoogleTestFixtureAdapter_4459),
    pub TearDown: unsafe fn(*mut GoogleTestFixtureAdapter_4459),
    pub TestBody: unsafe fn(*mut GoogleTestFixtureAdapter_4459),
    pub Setup: unsafe fn(*mut GoogleTestFixtureAdapter_4459) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GoogleTestFixtureAdapter_4459_VTABLE: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapter_4459_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [1336],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapter_4459_vtable {
            destroy: GoogleTestFixtureAdapter_4459::dtor,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_4459::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: GoogleTestFixtureAdapter_4459::SetUp,
            TearDown: GoogleTestFixtureAdapter_4459::TearDown,
            TestBody: GoogleTestFixtureAdapter_4459::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [-1336, -1336, -1336],
        offset_to_top: -1336,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter_4459::dtor((p0 as *mut u8).sub(1336) as *mut GoogleTestFixtureAdapter_4459)
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_4459::dtor((p0 as *mut u8).sub(1336) as *mut GoogleTestFixtureAdapter_4459);
                rt::operator_delete((p0 as *mut u8).sub(1336) as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_4459::SetUp((p0 as *mut u8).sub(1336) as *mut GoogleTestFixtureAdapter_4459)
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_4459::TearDown((p0 as *mut u8).sub(1336) as *mut GoogleTestFixtureAdapter_4459)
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
        PerFuzzTestFixture::dtor((this as *mut u8).add(1336) as *mut PerFuzzTestFixture);
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        SimplifiedLoweringTest::dtor(this as *mut SimplifiedLoweringTest);
    }
}

impl GoogleTestFixtureAdapter_ModuleGraphTest_a649 {
    #[inline]
    pub unsafe fn SetUp(this: *mut Self) { Test::SetUp(this as *mut Test); }
}

impl GoogleTestFixtureAdapter_TestWithContext_c75b {
    #[inline]
    pub unsafe fn SetUp(this: *mut Self) { Test::SetUp(this as *mut Test); }
}

impl GoogleTestFixtureAdapter_TestWithPlatform_a22b {
    #[inline]
    pub unsafe fn SetUp(this: *mut Self) { Test::SetUp(this as *mut Test); }
}

impl GoogleTestFixtureAdapter_14c1 {
    #[inline]
    pub unsafe fn SetUp(this: *mut Self) { Test::SetUp(this as *mut Test); }
}

impl GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture {
    #[inline]
    pub unsafe fn SetUp(this: *mut Self) { Test::SetUp(this as *mut Test); }
}

impl GoogleTestFixtureAdapter_4459 {
    #[inline]
    pub unsafe fn SetUp(this: *mut Self) { Test::SetUp(this as *mut Test); }
}

impl GoogleTestFixtureAdapter_ModuleGraphTest_a649 {
    #[inline]
    pub unsafe fn TearDown(this: *mut Self) { Test::TearDown(this as *mut Test); }
}

impl GoogleTestFixtureAdapter_TestWithContext_c75b {
    #[inline]
    pub unsafe fn TearDown(this: *mut Self) { Test::TearDown(this as *mut Test); }
}

impl GoogleTestFixtureAdapter_TestWithPlatform_a22b {
    #[inline]
    pub unsafe fn TearDown(this: *mut Self) { Test::TearDown(this as *mut Test); }
}

impl GoogleTestFixtureAdapter_14c1 {
    #[inline]
    pub unsafe fn TearDown(this: *mut Self) { Test::TearDown(this as *mut Test); }
}

impl GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture {
    #[inline]
    pub unsafe fn TearDown(this: *mut Self) { Test::TearDown(this as *mut Test); }
}

impl GoogleTestFixtureAdapter_4459 {
    #[inline]
    pub unsafe fn TearDown(this: *mut Self) { Test::TearDown(this as *mut Test); }
}

impl GoogleTestFixtureAdapter_ModuleGraphTest_a649 {
    #[inline]
    pub unsafe fn SetUpTestSuite() {}
}

impl GoogleTestFixtureAdapter_TestWithContext_c75b {
    #[inline]
    pub unsafe fn SetUpTestSuite() {}
}

impl GoogleTestFixtureAdapter_TestWithPlatform_a22b {
    #[inline]
    pub unsafe fn SetUpTestSuite() {}
}

impl GoogleTestFixtureAdapter_14c1 {
    #[inline]
    pub unsafe fn SetUpTestSuite() {}
}

impl GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture {
    #[inline]
    pub unsafe fn SetUpTestSuite() {}
}

impl GoogleTestFixtureAdapter_4459 {
    #[inline]
    pub unsafe fn SetUpTestSuite() {}
}

impl GoogleTestFixtureAdapter_ModuleGraphTest_a649 {
    #[inline]
    pub unsafe fn TearDownTestSuite() {}
}

impl GoogleTestFixtureAdapter_TestWithContext_c75b {
    #[inline]
    pub unsafe fn TearDownTestSuite() {}
}

impl GoogleTestFixtureAdapter_TestWithPlatform_a22b {
    #[inline]
    pub unsafe fn TearDownTestSuite() {}
}

impl GoogleTestFixtureAdapter_14c1 {
    #[inline]
    pub unsafe fn TearDownTestSuite() {}
}

impl GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture {
    #[inline]
    pub unsafe fn TearDownTestSuite() {}
}

impl GoogleTestFixtureAdapter_4459 {
    #[inline]
    pub unsafe fn TearDownTestSuite() {}
}

impl GoogleTestFixtureAdapter_ModuleGraphTest_a649 {
    #[inline]
    pub unsafe fn TestBody(this: *mut Self) {}
}

impl GoogleTestFixtureAdapter_TestWithContext_c75b {
    #[inline]
    pub unsafe fn TestBody(this: *mut Self) {}
}

impl GoogleTestFixtureAdapter_TestWithPlatform_a22b {
    #[inline]
    pub unsafe fn TestBody(this: *mut Self) {}
}

impl GoogleTestFixtureAdapter_14c1 {
    #[inline]
    pub unsafe fn TestBody(this: *mut Self) {}
}

impl GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture {
    #[inline]
    pub unsafe fn TestBody(this: *mut Self) {}
}

impl GoogleTestFixtureAdapter_4459 {
    #[inline]
    pub unsafe fn TestBody(this: *mut Self) {}
}
