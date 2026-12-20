// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/module-generation-fuzztest.cc

use crate::include::v8_internal::KB;
use crate::include::v8_isolate::Isolate;
use crate::lib::__iterator::access::{__Cr_begin_T_23_2e67b, __Cr_end_T_28_45b61};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::{vector_ExportData, vector_JsType, vector_tuple_i32_i32_vector_u8_bool};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::lib::tuple::tuple_i32_i32_vector_u8_bool;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::platform::platform::Stack;
use crate::src::base::vector::base_VectorOf_T_256_0bc23;
use crate::src::codegen::cpu_features::{AVX, CpuFeatures};
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::wasm::fuzzing::random_module_generation::{
    GenerateRandomWasmModule, GenerateWasmModuleForRevec, WasmModuleGenerationOptions, kGenerateSIMD,
};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::fuzzer_common::{EnableExperimentalWasmFeatures, SyncCompileAndExecuteAgainstReference};
use crate::test_::unittests::test_utils::{TestWithIsolate, WithContextMixin};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    Arbitrary_bool, Arbitrary_i32, Arbitrary_u8, VectorOf_ArbitraryImpl_u8,
};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter_TestWithContext_c75b, GoogleTestFixtureAdapter_TestWithContext_c75b_vtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{ArbitraryImpl, ArbitraryImpl_bool};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ContainerOfImplBase_911b, SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixture_vtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBase_i32_i32_vector_u8, DefaultRegistrationBase_i32_i32_vector_u8_bool,
    GetRegistrationWithFixture, Registration_040b, Registration_06c6, Registration_338b, Registration_5795,
    Registration_78b3,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, Test_Setup_should_be_spelled_SetUp};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGenerationTest {
    pub base_TestWithContext: WithContextMixin<TestWithIsolate>,
    pub allocator_: AccountingAllocator,
    pub zone_: Zone,
    pub base_PerFuzzTestFixture: PerFuzzTestFixture,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGenerationTest_vtable {
    pub destroy: unsafe fn(*mut ModuleGenerationTest),
    pub delete: unsafe fn(*mut ModuleGenerationTest),
    pub SetUp: unsafe fn(*mut ModuleGenerationTest),
    pub TearDown: unsafe fn(*mut ModuleGenerationTest),
    pub TestBody: unsafe fn(*mut ModuleGenerationTest),
    pub Setup: unsafe fn(*mut ModuleGenerationTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleGenerationTest_VTABLE: rt::Const<(
    rt::VTableOf<ModuleGenerationTest_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(ModuleGenerationTest, base_PerFuzzTestFixture) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ModuleGenerationTest_vtable {
            destroy: ModuleGenerationTest::dtor,
            delete: |p0| unsafe {
                ModuleGenerationTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(
                    p0 as *mut GoogleTestFixtureAdapter_TestWithContext_c75b,
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(
                    p0 as *mut GoogleTestFixtureAdapter_TestWithContext_c75b,
                )
            },
            TestBody: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::TestBody(
                    p0 as *mut GoogleTestFixtureAdapter_TestWithContext_c75b,
                )
            },
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(ModuleGenerationTest, base_PerFuzzTestFixture) as isize),
            -(offset_of!(ModuleGenerationTest, base_PerFuzzTestFixture) as isize),
            -(offset_of!(ModuleGenerationTest, base_PerFuzzTestFixture) as isize),
        ],
        offset_to_top: -(offset_of!(ModuleGenerationTest, base_PerFuzzTestFixture) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                ModuleGenerationTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(ModuleGenerationTest, base_PerFuzzTestFixture))
                        as *mut ModuleGenerationTest,
                )
            },
            delete: |p0| unsafe {
                ModuleGenerationTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(ModuleGenerationTest, base_PerFuzzTestFixture))
                        as *mut ModuleGenerationTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(ModuleGenerationTest, base_PerFuzzTestFixture)) as *mut rt::c_void
                );
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(
                    (p0 as *mut u8).sub(184) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(
                    (p0 as *mut u8).sub(184) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
        },
    },
));

static ModuleGenerationTest_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapter_TestWithContext_c75b_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [184],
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
        offsets: [-184, -184, -184],
        offset_to_top: -184,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::dtor(
                    (p0 as *mut u8).sub(184) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::dtor(
                    (p0 as *mut u8).sub(184) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                );
                rt::operator_delete((p0 as *mut u8).sub(184) as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(
                    (p0 as *mut u8).sub(184) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(
                    (p0 as *mut u8).sub(184) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
        },
    },
));
pub static ModuleGenerationTest_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const ModuleGenerationTest_VTABLE.0.0.slots as *const rt::Table,
    &raw const ModuleGenerationTest_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const ModuleGenerationTest_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const ModuleGenerationTest_VTABLE.0.1.slots as *const rt::Table,
]);

impl ModuleGenerationTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *((this as *mut u8).add(offset_of!(Self, base_PerFuzzTestFixture)) as *mut PerFuzzTestFixture) =
            PerFuzzTestFixture::new();
        Self::ctor_base(this, ModuleGenerationTest_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter_TestWithContext_c75b::ctor_base(
            this as *mut GoogleTestFixtureAdapter_TestWithContext_c75b,
            vtt.add(1),
        );
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator_, c"ModuleGenerationTest".as_ptr());
        // Centipede has a default stack limit of 128kB. Thus also lower V8's stack
        // limit so something even smaller, so we catch stack overflows before
        // Centipede terminates the process.
        Isolate::SetStackLimit(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Stack::GetStackStart().to_usize().wrapping_sub((100 * KB) as usize),
        );
        // Enable GC, required by `ResetTypeCanonicalizer`.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).expose_gc, true);
        // Random module generation mixed the old and new EH proposal; allow that
        // generally.
        // Note that for libfuzzer fuzzers this is implied by `--fuzzing`, but for
        // now we are more selective here and only enable this one flag.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_allow_mixed_eh_for_testing, true);
        EnableExperimentalWasmFeatures(TestWithIsolate::isolate(this as *const TestWithIsolate));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, ModuleGenerationTest_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::dtor(
            (this as *mut u8).add(offset_of!(Self, base_PerFuzzTestFixture)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
        GoogleTestFixtureAdapter_TestWithContext_c75b::dtor_base(
            this as *mut GoogleTestFixtureAdapter_TestWithContext_c75b,
            vtt.add(1),
        );
    }

    /// The different fuzztest targets.
    pub unsafe fn TestMVP(this: *mut Self, tier_mask: i32, debug_mask: i32, input: *const vector_JsType) {
        Self::Test(this, WasmModuleGenerationOptions::MVP(), tier_mask, debug_mask, input, true);
    }

    pub unsafe fn TestSimd(
        this: *mut Self,
        tier_mask: i32,
        debug_mask: i32,
        input: *const vector_JsType,
        allow_avx: bool,
    ) {
        Self::Test(this, WasmModuleGenerationOptions::Simd(), tier_mask, debug_mask, input, allow_avx);
    }

    pub unsafe fn TestGC(this: *mut Self, tier_mask: i32, debug_mask: i32, input: *const vector_JsType) {
        Self::Test(this, WasmModuleGenerationOptions::WasmGC(), tier_mask, debug_mask, input, true);
    }

    pub unsafe fn TestRevec(this: *mut Self, tier_mask: i32, debug_mask: i32, input: *const vector_JsType) {
        // Set the tier mask to deterministically test a combination of Liftoff and
        // Turbofan.
        rt::local!(tier_mask_scope, FlagScope<i32>);
        FlagScope::<i32>::ctor(tier_mask_scope, &raw mut (*v8_flags.p()).wasm_tier_mask_for_testing, tier_mask);
        let _tier_mask_scope = rt::guard(tier_mask_scope);
        // Generate debug code for some Liftoff functions.
        rt::local!(debug_mask_scope, FlagScope<i32>);
        FlagScope::<i32>::ctor(debug_mask_scope, &raw mut (*v8_flags.p()).wasm_debug_mask_for_testing, debug_mask);
        let _debug_mask_scope = rt::guard(debug_mask_scope);
        Zone::Reset(&raw mut (*this).zone_);
        // V8 unittests run on some bots that disable SIMD support. Check that
        // SIMD is supported before generating a module for revec to avoid failing
        // validation.
        if !CpuFeatures::SupportsSimd128() {
            return;
        }
        let wire_bytes = GenerateWasmModuleForRevec(&raw mut (*this).zone_, base_VectorOf_T_256_0bc23::<u8>(input))
            .to_Vector_const_u8_u8();
        let kRequireValid = true;
        SyncCompileAndExecuteAgainstReference(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            wire_bytes,
            kRequireValid,
        );
    }

    pub unsafe fn TestAll(this: *mut Self, tier_mask: i32, debug_mask: i32, input: *const vector_JsType) {
        Self::Test(this, WasmModuleGenerationOptions::All(), tier_mask, debug_mask, input, true);
    }

    pub unsafe fn Test(
        this: *mut Self,
        mut options: WasmModuleGenerationOptions,
        tier_mask: i32,
        debug_mask: i32,
        input: *const vector_JsType,
        allow_avx: bool,
    ) {
        let disable_avx = !allow_avx && CpuFeatures::IsSupported(AVX);
        // !AVX implies !AVX2 and !FMA3.
        let kAvxFeatures = EnumSet::<u32, u32> { bits_: 608, _of: std::marker::PhantomData };
        if disable_avx {
            CpuFeatures::SetUnsupported_CpuFeatureSet(kAvxFeatures);
        }
        // Set the tier mask to deterministically test a combination of Liftoff and
        // Turbofan.
        rt::local!(tier_mask_scope, FlagScope<i32>);
        FlagScope::<i32>::ctor(tier_mask_scope, &raw mut (*v8_flags.p()).wasm_tier_mask_for_testing, tier_mask);
        let _tier_mask_scope = rt::guard(tier_mask_scope);
        // Generate debug code for some Liftoff functions.
        rt::local!(debug_mask_scope, FlagScope<i32>);
        FlagScope::<i32>::ctor(debug_mask_scope, &raw mut (*v8_flags.p()).wasm_debug_mask_for_testing, debug_mask);
        let _debug_mask_scope = rt::guard(debug_mask_scope);
        // Do not generate SIMD if the CPU does not support SIMD.
        if options.generate_simd() && !CpuFeatures::SupportsSimd128() {
            options = WasmModuleGenerationOptions::new(options.base.op_sub_WasmModuleGenerationOption(kGenerateSIMD));
        }
        Zone::Reset(&raw mut (*this).zone_);
        let wire_bytes = GenerateRandomWasmModule(
            &raw mut (*this).zone_,
            options,
            base_VectorOf_T_256_0bc23::<u8>(input),
            std::ptr::null_mut::<vector_ExportData>(),
            std::ptr::null_mut::<vector_ExportData>(),
        )
        .to_Vector_const_u8_u8();
        let kRequireValid = true;
        SyncCompileAndExecuteAgainstReference(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            wire_bytes,
            kRequireValid,
        );
        if disable_avx {
            CpuFeatures::SetSupported_CpuFeatureSet(kAvxFeatures);
        }
    }
}

#[inline]
pub unsafe fn tier_mask_domain(ret: *mut ArbitraryImpl<i32>) { Arbitrary_i32(ret); }

#[inline]
pub unsafe fn debug_mask_domain(ret: *mut ArbitraryImpl<i32>) { Arbitrary_i32(ret); }

#[inline]
pub unsafe fn wire_bytes_domain(ret: *mut SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8) {
    {
        rt::temp!(t_2, ArbitraryImpl<u8>);
        rt::temp!(t_1, SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8);
        VectorOf_ArbitraryImpl_u8(t_1.p(), {
            Arbitrary_u8(t_2.p());
            t_2.live()
        });
        SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8::internal_ctor_SequenceContainerOfImpl_vector_u8_ArbitraryImpl_f0125(ret, ContainerOfImplBase_911b::WithMaxSize(ContainerOfImplBase_911b::WithMinSize(t_1.live() as *mut ContainerOfImplBase_911b, 1) as *mut ContainerOfImplBase_911b, 512));
    }
}

pub unsafe fn SimdSeeds(ret: *mut vector_tuple_i32_i32_vector_u8_bool) {
    let VectorFromCstr = SimdSeeds_Lambda { _empty: 0 };
    // Regression test for https://crbug.com/469286969.
    let mut regress_469286969: tuple_i32_i32_vector_u8_bool = {
        rt::temp!(t_1, vector_JsType);
        SimdSeeds_Lambda::call_44(t_1.p(), &raw const VectorFromCstr, rt::literal(b"F\xa8\xa8\xa8\xa8\xa8\xa8\xa8\xe8\xa8\xe1\xa8\x1f\x1f\x1f\xe7\x83\xe7\xe7\xe7\xe7\xe7\xe7\xe7\xe7\xe7\xe7\xe7\xe7\xa8N\x1f\x1fu\x1f\x1f\xa8\xa8\xbe\xbe\xbe\xbe\xa8\0"));
        tuple_i32_i32_vector_u8_bool::new_i32_i32_vector_u8_bool_0(1, 0, t_1.live(), &mut false)
    };
    let _regress_469286969 = rt::guard(&raw mut regress_469286969);
    {
        rt::temp!(t_2, [tuple_i32_i32_vector_u8_bool; 1]);
        tuple_i32_i32_vector_u8_bool::ctor_tuple_i32_i32_vector_u8_bool_ref(
            t_2.p() as *mut tuple_i32_i32_vector_u8_bool,
            &raw const regress_469286969,
        );
        vector_tuple_i32_i32_vector_u8_bool::ctor_initializer_list_tuple_i32_i32_vector_u8_bool(
            ret,
            initializer_list::<tuple_i32_i32_vector_u8_bool> {
                __begin_: t_2.live() as *const tuple_i32_i32_vector_u8_bool,
                __size_: 1,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdSeeds_Lambda {
    pub _empty: u8,
}

impl SimdSeeds_Lambda {
    #[inline]
    pub unsafe fn call_44(ret: *mut vector_JsType, this: *const Self, str_: *const [i8; 44]) {
        vector_JsType::ctor_const_i8_ptr_0(
            ret,
            __Cr_begin_T_23_2e67b::<i8, 44>(str_),
            __Cr_end_T_28_45b61::<i8, 44>(str_).sub(1),
        );
    }
}

pub static fuzztest_reg___ModuleGenerationTest___TestAll: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg___ModuleGenerationTest___TestAll() {
    _ = {
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_2, Registration_040b);
        rt::temp!(t_6, ArbitraryImpl<i32>);
        rt::temp!(t_7, ArbitraryImpl<i32>);
        rt::temp!(t_8, SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8);
        rt::temp!(t_1, Registration_78b3);
        *RegistrationToken::op_assign_0bd9(&mut RegistrationToken { _empty: 0 }, {
            Registration_040b::WithDomains_240a(
                t_1.p(),
                {
                    GetRegistrationWithFixture::<ModuleGenerationTest, DefaultRegistrationBase_i32_i32_vector_u8>(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"ModuleGenerationTest".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(t_4.p(), c"TestAll".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_4.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(
                                t_5.p(),
                                c"../../test/unittests/wasm/module-generation-fuzztest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_5.live()
                        },
                        157,
                        rt::MemberFn::new(
                            ModuleGenerationTest::TestAll
                                as unsafe fn(*mut ModuleGenerationTest, i32, i32, *const vector_JsType),
                        ),
                    );
                    t_2.live()
                },
                {
                    tier_mask_domain(t_6.p());
                    t_6.live()
                },
                {
                    debug_mask_domain(t_7.p());
                    t_7.live()
                },
                {
                    wire_bytes_domain(t_8.p());
                    t_8.live()
                },
            );
            t_1.live()
        })
    };
}

pub static fuzztest_reg___ModuleGenerationTest___TestSimd: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg___ModuleGenerationTest___TestSimd() {
    _ = {
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_6, basic_string<i8>);
        rt::temp!(t_3, Registration_5795);
        rt::temp!(t_7, ArbitraryImpl<i32>);
        rt::temp!(t_8, ArbitraryImpl<i32>);
        rt::temp!(t_9, SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8);
        rt::temp!(t_10, ArbitraryImpl_bool);
        rt::temp!(t_2, Registration_338b);
        rt::temp!(t_11, vector_tuple_i32_i32_vector_u8_bool);
        rt::temp!(t_1, Registration_06c6);
        *RegistrationToken::op_assign_4b7e(&mut RegistrationToken { _empty: 0 }, {
            Registration_338b::internal_WithSeeds_Span_14a1_e670b(
                t_1.p(),
                {
                    Registration_5795::WithDomains_0ea5(
                        t_2.p(),
                        {
                            GetRegistrationWithFixture::<
                                ModuleGenerationTest,
                                DefaultRegistrationBase_i32_i32_vector_u8_bool,
                            >(
                                t_3.p(),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_4.p(),
                                        c"ModuleGenerationTest".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_4.live()
                                },
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_5.p(),
                                        c"TestSimd".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_5.live()
                                },
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_6.p(),
                                        c"../../test/unittests/wasm/module-generation-fuzztest.cc".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_6.live()
                                },
                                160,
                                rt::MemberFn::new(
                                    ModuleGenerationTest::TestSimd
                                        as unsafe fn(*mut ModuleGenerationTest, i32, i32, *const vector_JsType, bool),
                                ),
                            );
                            t_3.live()
                        },
                        {
                            tier_mask_domain(t_7.p());
                            t_7.live()
                        },
                        {
                            debug_mask_domain(t_8.p());
                            t_8.live()
                        },
                        {
                            wire_bytes_domain(t_9.p());
                            t_9.live()
                        },
                        {
                            Arbitrary_bool(t_10.p());
                            t_10.live()
                        },
                    );
                    t_2.live()
                },
                <Span<tuple_i32_i32_vector_u8_bool>>::new_T_247({
                    SimdSeeds(t_11.p());
                    t_11.live()
                }),
            );
            t_1.live()
        })
    };
}

pub static fuzztest_reg___ModuleGenerationTest___TestGC: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg___ModuleGenerationTest___TestGC() {
    _ = {
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_2, Registration_040b);
        rt::temp!(t_6, ArbitraryImpl<i32>);
        rt::temp!(t_7, ArbitraryImpl<i32>);
        rt::temp!(t_8, SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8);
        rt::temp!(t_1, Registration_78b3);
        *RegistrationToken::op_assign_0bd9(&mut RegistrationToken { _empty: 0 }, {
            Registration_040b::WithDomains_240a(
                t_1.p(),
                {
                    GetRegistrationWithFixture::<ModuleGenerationTest, DefaultRegistrationBase_i32_i32_vector_u8>(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"ModuleGenerationTest".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(t_4.p(), c"TestGC".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_4.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(
                                t_5.p(),
                                c"../../test/unittests/wasm/module-generation-fuzztest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_5.live()
                        },
                        165,
                        rt::MemberFn::new(
                            ModuleGenerationTest::TestGC
                                as unsafe fn(*mut ModuleGenerationTest, i32, i32, *const vector_JsType),
                        ),
                    );
                    t_2.live()
                },
                {
                    tier_mask_domain(t_6.p());
                    t_6.live()
                },
                {
                    debug_mask_domain(t_7.p());
                    t_7.live()
                },
                {
                    wire_bytes_domain(t_8.p());
                    t_8.live()
                },
            );
            t_1.live()
        })
    };
}

pub static fuzztest_reg___ModuleGenerationTest___TestMVP: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg___ModuleGenerationTest___TestMVP() {
    _ = {
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_2, Registration_040b);
        rt::temp!(t_6, ArbitraryImpl<i32>);
        rt::temp!(t_7, ArbitraryImpl<i32>);
        rt::temp!(t_8, SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8);
        rt::temp!(t_1, Registration_78b3);
        *RegistrationToken::op_assign_0bd9(&mut RegistrationToken { _empty: 0 }, {
            Registration_040b::WithDomains_240a(
                t_1.p(),
                {
                    GetRegistrationWithFixture::<ModuleGenerationTest, DefaultRegistrationBase_i32_i32_vector_u8>(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"ModuleGenerationTest".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(t_4.p(), c"TestMVP".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_4.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(
                                t_5.p(),
                                c"../../test/unittests/wasm/module-generation-fuzztest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_5.live()
                        },
                        168,
                        rt::MemberFn::new(
                            ModuleGenerationTest::TestMVP
                                as unsafe fn(*mut ModuleGenerationTest, i32, i32, *const vector_JsType),
                        ),
                    );
                    t_2.live()
                },
                {
                    tier_mask_domain(t_6.p());
                    t_6.live()
                },
                {
                    debug_mask_domain(t_7.p());
                    t_7.live()
                },
                {
                    wire_bytes_domain(t_8.p());
                    t_8.live()
                },
            );
            t_1.live()
        })
    };
}

pub static fuzztest_reg___ModuleGenerationTest___TestRevec: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg___ModuleGenerationTest___TestRevec() {
    _ = {
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_2, Registration_040b);
        rt::temp!(t_6, ArbitraryImpl<i32>);
        rt::temp!(t_7, ArbitraryImpl<i32>);
        rt::temp!(t_8, SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8);
        rt::temp!(t_1, Registration_78b3);
        *RegistrationToken::op_assign_0bd9(&mut RegistrationToken { _empty: 0 }, {
            Registration_040b::WithDomains_240a(
                t_1.p(),
                {
                    GetRegistrationWithFixture::<ModuleGenerationTest, DefaultRegistrationBase_i32_i32_vector_u8>(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"ModuleGenerationTest".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(t_4.p(), c"TestRevec".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_4.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(
                                t_5.p(),
                                c"../../test/unittests/wasm/module-generation-fuzztest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_5.live()
                        },
                        171,
                        rt::MemberFn::new(
                            ModuleGenerationTest::TestRevec
                                as unsafe fn(*mut ModuleGenerationTest, i32, i32, *const vector_JsType),
                        ),
                    );
                    t_2.live()
                },
                {
                    tier_mask_domain(t_6.p());
                    t_6.live()
                },
                {
                    debug_mask_domain(t_7.p());
                    t_7.live()
                },
                {
                    wire_bytes_domain(t_8.p());
                    t_8.live()
                },
            );
            t_1.live()
        })
    };
}
