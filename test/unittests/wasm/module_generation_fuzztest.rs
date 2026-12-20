// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/module-generation-fuzztest.cc

use crate::experimental::redline::base::json_parser::Construct;
use crate::include::v8_internal::KB;
use crate::include::v8_isolate::Isolate;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::types::span::Span;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{begin_const, end_const};
use crate::lib::memory::allocator;
use crate::lib::optional::OptionalU8VectorDictionaryEntry;
use crate::lib::string::basic_string;
use crate::lib::tuple::TupleI32U8U8;
use crate::lib::vector::{VectorExportData, VectorI32TupleAllocatorI32Tuple, VectorWasmType};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::platform::platform::Stack;
use crate::src::base::vector::{ConstVector, vector_of_2};
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::wasm::fuzzing::random_module_generation::{
    WasmModuleGenerationOption, WasmModuleGenerationOptions, generate_random_wasm_module,
    generate_wasm_module_for_revec,
};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::fuzzer_common::{
    enable_experimental_wasm_features, sync_compile_and_execute_against_reference,
};
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::fuzztest::src::fuzztest::domain_core;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{arbitrary, arbitrary_bool};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapterTestWithContext, GoogleTestFixtureAdapterVtableTestWithContext,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::AggregateOfImplI32ArbitraryImplBool;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{ArbitraryImpl, ArbitraryImplBool};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ContainerOfImplBaseU8, SequenceContainerOfImplU8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::TypedDomainConceptVtable;
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixtureVtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBaseU8, DefaultRegistrationBaseU8Allocator, RegistrationI32DefaultRegistrationBaseBool,
    RegistrationI32DefaultRegistrationBaseU8, RegistrationI32RegistrationWithDomainsBaseBool,
    RegistrationI32RegistrationWithDomainsBaseRegistrationWithSeedsBase, RegistrationI32RegistrationWithDomainsBaseU8,
    RegistrationWithDomainsBaseU8, RegistrationWithDomainsBaseU8Allocator, RegistrationWithSeedsBase,
    get_registration_with_fixture,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::ContainerDictionary;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestSetupShouldBeSpelledSetUp};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGenerationTest {
    pub base_fixture: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
    pub allocator: AccountingAllocator,
    pub zone: Zone,
    pub base_instantiation_type: PerFuzzTestFixture,
}

impl ModuleGenerationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *((this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture) =
            PerFuzzTestFixture::new();
        Self::construct_base(this, MODULE_GENERATION_TEST_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapterTestWithContext::construct_base(
            this as *mut GoogleTestFixtureAdapterTestWithContext,
            vtt.add(1),
        );
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"ModuleGenerationTest".as_ptr());
        // Centipede has a default stack limit of 128kB. Thus also lower V8's stack
        // limit so something even smaller, so we catch stack overflows before
        // Centipede terminates the process.
        Isolate::set_stack_limit(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Stack::get_stack_start().to_usize().wrapping_sub((100 * KB) as usize),
        );
        // Enable GC, required by `reset_type_canonicalizer`.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).expose_gc, true);
        // Random module generation mixed the old and new EH proposal; allow that
        // generally.
        // Note that for libfuzzer fuzzers this is implied by `--fuzzing`, but for
        // now we are more selective here and only enable this one flag.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_allow_mixed_eh_for_testing, true);
        enable_experimental_wasm_features(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, MODULE_GENERATION_TEST_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::destroy(
            (this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        GoogleTestFixtureAdapterTestWithContext::destroy_base(
            this as *mut GoogleTestFixtureAdapterTestWithContext,
            vtt.add(1),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGenerationTestVtable {
    pub destroy: unsafe fn(*mut ModuleGenerationTest),
    pub delete: unsafe fn(*mut ModuleGenerationTest),
    pub set_up: unsafe fn(*mut ModuleGenerationTest),
    pub tear_down: unsafe fn(*mut ModuleGenerationTest),
    pub test_body: unsafe fn(*mut ModuleGenerationTest),
    pub setup: unsafe fn(*mut ModuleGenerationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_GENERATION_TEST_VTABLE: rt::Const<(
    rt::VTableOf<ModuleGenerationTestVtable, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(ModuleGenerationTest, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ModuleGenerationTestVtable {
            destroy: ModuleGenerationTest::destroy,
            delete: |p0| unsafe {
                ModuleGenerationTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::set_up(p0 as *mut GoogleTestFixtureAdapterTestWithContext)
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::tear_down(p0 as *mut GoogleTestFixtureAdapterTestWithContext)
            },
            test_body: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::test_body(p0 as *mut GoogleTestFixtureAdapterTestWithContext)
            },
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(ModuleGenerationTest, base_instantiation_type) as isize),
            -(offset_of!(ModuleGenerationTest, base_instantiation_type) as isize),
            -(offset_of!(ModuleGenerationTest, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(ModuleGenerationTest, base_instantiation_type) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                ModuleGenerationTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(ModuleGenerationTest, base_instantiation_type))
                        as *mut ModuleGenerationTest,
                )
            },
            delete: |p0| unsafe {
                ModuleGenerationTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(ModuleGenerationTest, base_instantiation_type))
                        as *mut ModuleGenerationTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(ModuleGenerationTest, base_instantiation_type)) as *mut rt::c_void
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::set_up(
                    (p0 as *mut u8).sub(184) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::tear_down(
                    (p0 as *mut u8).sub(184) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
        },
    },
));

static MODULE_GENERATION_TEST_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtableTestWithContext, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [184],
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
        offsets: [-184, -184, -184],
        offset_to_top: -184,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::destroy(
                    (p0 as *mut u8).sub(184) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::destroy(
                    (p0 as *mut u8).sub(184) as *mut GoogleTestFixtureAdapterTestWithContext
                );
                rt::operator_delete((p0 as *mut u8).sub(184) as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::set_up(
                    (p0 as *mut u8).sub(184) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::tear_down(
                    (p0 as *mut u8).sub(184) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
        },
    },
));
pub static MODULE_GENERATION_TEST_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const MODULE_GENERATION_TEST_VTABLE.0.0.slots as *const rt::Table,
    &raw const MODULE_GENERATION_TEST_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const MODULE_GENERATION_TEST_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const MODULE_GENERATION_TEST_VTABLE.0.1.slots as *const rt::Table,
]);

impl Construct for ModuleGenerationTest {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { ModuleGenerationTest::construct(this) }
}

impl ModuleGenerationTest {
    /// The different fuzztest targets.
    pub unsafe fn test_mvp(this: *mut Self, tier_mask: i32, debug_mask: i32, input: *const VectorWasmType) {
        Self::test(this, WasmModuleGenerationOptions::mvp(), tier_mask, debug_mask, input, true);
    }

    pub unsafe fn test_simd(
        this: *mut Self,
        tier_mask: i32,
        debug_mask: i32,
        input: *const VectorWasmType,
        allow_avx: bool,
    ) {
        Self::test(this, WasmModuleGenerationOptions::simd(), tier_mask, debug_mask, input, allow_avx);
    }

    pub unsafe fn test_gc(this: *mut Self, tier_mask: i32, debug_mask: i32, input: *const VectorWasmType) {
        Self::test(this, WasmModuleGenerationOptions::wasm_gc(), tier_mask, debug_mask, input, true);
    }

    pub unsafe fn test_revec(this: *mut Self, tier_mask: i32, debug_mask: i32, input: *const VectorWasmType) {
        // Set the tier mask to deterministically test a combination of Liftoff and
        // Turbofan.
        rt::object!(
            tier_mask_scope =
                FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tier_mask_for_testing, tier_mask)
        );
        // Generate debug code for some Liftoff functions.
        rt::object!(
            debug_mask_scope =
                FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_debug_mask_for_testing, debug_mask)
        );
        Zone::reset(&raw mut (*this).zone);
        // V8 unittests run on some bots that disable SIMD support. Check that
        // SIMD is supported before generating a module for revec to avoid failing
        // validation.
        if !CpuFeatures::supports_simd128() {
            return;
        }
        let wire_bytes = generate_wasm_module_for_revec(
            &raw mut (*this).zone,
            vector_of_2::<*const VectorWasmType, ConstVector<u8>, *const u8, VectorWasmType>(input),
        )
        .to_u8_vector();
        let require_valid = true;
        sync_compile_and_execute_against_reference(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            wire_bytes,
            require_valid,
        );
    }

    pub unsafe fn test_all(this: *mut Self, tier_mask: i32, debug_mask: i32, input: *const VectorWasmType) {
        Self::test(this, WasmModuleGenerationOptions::all(), tier_mask, debug_mask, input, true);
    }

    pub unsafe fn test(
        this: *mut Self,
        mut options: WasmModuleGenerationOptions,
        tier_mask: i32,
        debug_mask: i32,
        input: *const VectorWasmType,
        allow_avx: bool,
    ) {
        let disable_avx = !allow_avx && CpuFeatures::is_supported(CpuFeature::AVX);
        // !AVX implies !AVX2 and !FMA3.
        let avx_features = EnumSet::<CpuFeature, u32> { bits: 608, _of: std::marker::PhantomData };
        if disable_avx {
            CpuFeatures::set_unsupported_cpu_feature_set(avx_features);
        }
        // Set the tier mask to deterministically test a combination of Liftoff and
        // Turbofan.
        rt::object!(
            tier_mask_scope =
                FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tier_mask_for_testing, tier_mask)
        );
        // Generate debug code for some Liftoff functions.
        rt::object!(
            debug_mask_scope =
                FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_debug_mask_for_testing, debug_mask)
        );
        // Do not generate SIMD if the CPU does not support SIMD.
        if options.generate_simd() && !CpuFeatures::supports_simd128() {
            options = WasmModuleGenerationOptions::new(options.base.sub_2(WasmModuleGenerationOption::GenerateSIMD));
        }
        Zone::reset(&raw mut (*this).zone);
        let wire_bytes = generate_random_wasm_module(
            &raw mut (*this).zone,
            options,
            vector_of_2::<*const VectorWasmType, ConstVector<u8>, *const u8, VectorWasmType>(input),
            std::ptr::null_mut::<VectorExportData>(),
            std::ptr::null_mut::<VectorExportData>(),
        )
        .to_u8_vector();
        let require_valid = true;
        sync_compile_and_execute_against_reference(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            wire_bytes,
            require_valid,
        );
        if disable_avx {
            CpuFeatures::set_supported_cpu_feature_set(avx_features);
        }
    }
}

#[inline]
pub unsafe fn tier_mask_domain(ret: *mut ArbitraryImpl<i32>) { arbitrary::<i32>(ret); }

#[inline]
pub unsafe fn debug_mask_domain(ret: *mut ArbitraryImpl<i32>) { arbitrary::<i32>(ret); }

#[inline]
pub unsafe fn wire_bytes_domain(ret: *mut SequenceContainerOfImplU8) {
    {
        rt::temp!(t, ArbitraryImpl<u8>);
        rt::temp!(t_2, SequenceContainerOfImplU8);
        domain_core::vector_of_2::<
            u8,
            ArbitraryImpl<u8>,
            VectorWasmType,
            ContainerDictionary<VectorWasmType>,
            OptionalU8VectorDictionaryEntry,
        >(t_2.p(), {
            arbitrary::<u8>(t.p());
            t.live()
        });
        SequenceContainerOfImplU8::construct_copy(
            ret,
            ContainerOfImplBaseU8::with_max_size(
                ContainerOfImplBaseU8::with_min_size(t_2.live() as *mut ContainerOfImplBaseU8, 1)
                    as *mut ContainerOfImplBaseU8,
                512,
            ),
        );
    }
}

pub unsafe fn simd_seeds(ret: *mut VectorI32TupleAllocatorI32Tuple) {
    let vector_from_cstr = SimdSeedsClosure { _empty: 0 };
    // Regression test for https://crbug.com/469286969.
    rt::scoped!(
        TupleI32U8U8,
        regress_469286969 = {
            rt::temp!(t, VectorWasmType);
            SimdSeedsClosure::call(t.p(), &raw const vector_from_cstr, rt::literal(b"F\xa8\xa8\xa8\xa8\xa8\xa8\xa8\xe8\xa8\xe1\xa8\x1f\x1f\x1f\xe7\x83\xe7\xe7\xe7\xe7\xe7\xe7\xe7\xe7\xe7\xe7\xe7\xe7\xa8N\x1f\x1fu\x1f\x1f\xa8\xa8\xbe\xbe\xbe\xbe\xa8\0"));
            TupleI32U8U8::with_u_i32(1, 0, t.live(), &mut false)
        }
    );
    {
        rt::temp!(t, [TupleI32U8U8; 1]);
        TupleI32U8U8::construct_copy_i32(t.p() as *mut TupleI32U8U8, &raw const regress_469286969);
        VectorI32TupleAllocatorI32Tuple::construct_from_initializer_list_initializer_list(
            ret,
            initializer_list::<TupleI32U8U8> { __begin: t.live() as *const TupleI32U8U8, __size: 1 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdSeedsClosure {
    pub _empty: u8,
}

impl SimdSeedsClosure {
    #[inline]
    pub unsafe fn call(ret: *mut VectorWasmType, this: *const Self, str_: *const [i8; 44]) {
        VectorWasmType::construct_with_first_first_4::<*const i8>(
            ret,
            begin_const::<i8, 44>(str_),
            end_const::<i8, 44>(str_).sub(1),
        );
    }
}

pub static FUZZTEST_REG_MODULE_GENERATION_TEST_TEST_ALL: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_module_generation_test_test_all() {
    _ = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_2, RegistrationI32DefaultRegistrationBaseU8);
        rt::temp!(t_5, ArbitraryImpl<i32>);
        rt::temp!(t_6, ArbitraryImpl<i32>);
        rt::temp!(t_7, SequenceContainerOfImplU8);
        rt::temp!(t_8, RegistrationI32RegistrationWithDomainsBaseU8);
        *RegistrationToken::assign::<
            ModuleGenerationTest,
            RegistrationWithDomainsBaseU8Allocator,
            ArbitraryImpl<i32>,
            ArbitraryImpl<i32>,
            SequenceContainerOfImplU8,
            i32,
            i32,
            VectorWasmType,
        >(&mut RegistrationToken { _empty: 0 }, {
            RegistrationI32DefaultRegistrationBaseU8::with_domains_move_u8(
                t_8.p(),
                {
                    get_registration_with_fixture::<ModuleGenerationTest, DefaultRegistrationBaseU8Allocator>(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"ModuleGenerationTest".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"TestAll".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/wasm/module-generation-fuzztest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        157,
                        rt::MemberFn::new(
                            ModuleGenerationTest::test_all
                                as unsafe fn(*mut ModuleGenerationTest, i32, i32, *const VectorWasmType),
                        ),
                    );
                    t_2.live()
                },
                {
                    tier_mask_domain(t_5.p());
                    t_5.live()
                },
                {
                    debug_mask_domain(t_6.p());
                    t_6.live()
                },
                {
                    wire_bytes_domain(t_7.p());
                    t_7.live()
                },
            );
            t_8.live()
        })
    };
}

pub static FUZZTEST_REG_MODULE_GENERATION_TEST_TEST_SIMD: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_module_generation_test_test_simd() {
    _ = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_3, RegistrationI32DefaultRegistrationBaseBool);
        rt::temp!(t_6, ArbitraryImpl<i32>);
        rt::temp!(t_7, ArbitraryImpl<i32>);
        rt::temp!(t_8, SequenceContainerOfImplU8);
        rt::temp!(t_9, ArbitraryImplBool);
        rt::temp!(t_2, RegistrationI32RegistrationWithDomainsBaseBool);
        rt::temp!(t_10, VectorI32TupleAllocatorI32Tuple);
        rt::temp!(t_11, RegistrationI32RegistrationWithDomainsBaseRegistrationWithSeedsBase);
        *RegistrationToken::assign::<
            ModuleGenerationTest,
            RegistrationWithSeedsBase<RegistrationWithDomainsBaseU8>,
            TupleI32U8U8,
            unsafe fn(*mut TupleI32U8U8, *mut TypedDomainConceptVtable<TupleI32U8U8>, BitGenRef),
            unsafe fn(*mut TupleI32U8U8, *const TypedDomainConceptVtable<TupleI32U8U8>, *const CopyableAny),
            AggregateOfImplI32ArbitraryImplBool,
            (),
            (),
        >(&mut RegistrationToken { _empty: 0 }, {
            RegistrationI32RegistrationWithDomainsBaseBool::with_seeds::<
                TupleI32U8U8,
                unsafe fn(*mut TupleI32U8U8, *mut TypedDomainConceptVtable<TupleI32U8U8>, BitGenRef),
                unsafe fn(*mut TupleI32U8U8, *const TypedDomainConceptVtable<TupleI32U8U8>, *const CopyableAny),
                ArbitraryImpl<i32>,
                ArbitraryImpl<i32>,
                SequenceContainerOfImplU8,
                ArbitraryImplBool,
                i32,
                i32,
                VectorWasmType,
                bool,
                AggregateOfImplI32ArbitraryImplBool,
                0,
            >(
                t_11.p(),
                {
                    RegistrationI32DefaultRegistrationBaseBool::with_domains_move_i32(
                        t_2.p(),
                        {
                            get_registration_with_fixture::<ModuleGenerationTest, DefaultRegistrationBaseU8>(
                                t_3.p(),
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t.p(),
                                        c"ModuleGenerationTest".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                },
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t_4.p(),
                                        c"TestSimd".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_4.live()
                                },
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t_5.p(),
                                        c"../../test/unittests/wasm/module-generation-fuzztest.cc".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_5.live()
                                },
                                160,
                                rt::MemberFn::new(
                                    ModuleGenerationTest::test_simd
                                        as unsafe fn(*mut ModuleGenerationTest, i32, i32, *const VectorWasmType, bool),
                                ),
                            );
                            t_3.live()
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
                        {
                            arbitrary_bool(t_9.p());
                            t_9.live()
                        },
                    );
                    t_2.live()
                },
                <Span<TupleI32U8U8>>::from_vector({
                    simd_seeds(t_10.p());
                    t_10.live()
                }),
            );
            t_11.live()
        })
    };
}

pub static FUZZTEST_REG_MODULE_GENERATION_TEST_TEST_GC: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_module_generation_test_test_gc() {
    _ = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_2, RegistrationI32DefaultRegistrationBaseU8);
        rt::temp!(t_5, ArbitraryImpl<i32>);
        rt::temp!(t_6, ArbitraryImpl<i32>);
        rt::temp!(t_7, SequenceContainerOfImplU8);
        rt::temp!(t_8, RegistrationI32RegistrationWithDomainsBaseU8);
        *RegistrationToken::assign::<
            ModuleGenerationTest,
            RegistrationWithDomainsBaseU8Allocator,
            ArbitraryImpl<i32>,
            ArbitraryImpl<i32>,
            SequenceContainerOfImplU8,
            i32,
            i32,
            VectorWasmType,
        >(&mut RegistrationToken { _empty: 0 }, {
            RegistrationI32DefaultRegistrationBaseU8::with_domains_move_u8(
                t_8.p(),
                {
                    get_registration_with_fixture::<ModuleGenerationTest, DefaultRegistrationBaseU8Allocator>(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"ModuleGenerationTest".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"TestGC".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/wasm/module-generation-fuzztest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        165,
                        rt::MemberFn::new(
                            ModuleGenerationTest::test_gc
                                as unsafe fn(*mut ModuleGenerationTest, i32, i32, *const VectorWasmType),
                        ),
                    );
                    t_2.live()
                },
                {
                    tier_mask_domain(t_5.p());
                    t_5.live()
                },
                {
                    debug_mask_domain(t_6.p());
                    t_6.live()
                },
                {
                    wire_bytes_domain(t_7.p());
                    t_7.live()
                },
            );
            t_8.live()
        })
    };
}

pub static FUZZTEST_REG_MODULE_GENERATION_TEST_TEST_MVP: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_module_generation_test_test_mvp() {
    _ = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_2, RegistrationI32DefaultRegistrationBaseU8);
        rt::temp!(t_5, ArbitraryImpl<i32>);
        rt::temp!(t_6, ArbitraryImpl<i32>);
        rt::temp!(t_7, SequenceContainerOfImplU8);
        rt::temp!(t_8, RegistrationI32RegistrationWithDomainsBaseU8);
        *RegistrationToken::assign::<
            ModuleGenerationTest,
            RegistrationWithDomainsBaseU8Allocator,
            ArbitraryImpl<i32>,
            ArbitraryImpl<i32>,
            SequenceContainerOfImplU8,
            i32,
            i32,
            VectorWasmType,
        >(&mut RegistrationToken { _empty: 0 }, {
            RegistrationI32DefaultRegistrationBaseU8::with_domains_move_u8(
                t_8.p(),
                {
                    get_registration_with_fixture::<ModuleGenerationTest, DefaultRegistrationBaseU8Allocator>(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"ModuleGenerationTest".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"TestMVP".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/wasm/module-generation-fuzztest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        168,
                        rt::MemberFn::new(
                            ModuleGenerationTest::test_mvp
                                as unsafe fn(*mut ModuleGenerationTest, i32, i32, *const VectorWasmType),
                        ),
                    );
                    t_2.live()
                },
                {
                    tier_mask_domain(t_5.p());
                    t_5.live()
                },
                {
                    debug_mask_domain(t_6.p());
                    t_6.live()
                },
                {
                    wire_bytes_domain(t_7.p());
                    t_7.live()
                },
            );
            t_8.live()
        })
    };
}

pub static FUZZTEST_REG_MODULE_GENERATION_TEST_TEST_REVEC: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_module_generation_test_test_revec() {
    _ = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_2, RegistrationI32DefaultRegistrationBaseU8);
        rt::temp!(t_5, ArbitraryImpl<i32>);
        rt::temp!(t_6, ArbitraryImpl<i32>);
        rt::temp!(t_7, SequenceContainerOfImplU8);
        rt::temp!(t_8, RegistrationI32RegistrationWithDomainsBaseU8);
        *RegistrationToken::assign::<
            ModuleGenerationTest,
            RegistrationWithDomainsBaseU8Allocator,
            ArbitraryImpl<i32>,
            ArbitraryImpl<i32>,
            SequenceContainerOfImplU8,
            i32,
            i32,
            VectorWasmType,
        >(&mut RegistrationToken { _empty: 0 }, {
            RegistrationI32DefaultRegistrationBaseU8::with_domains_move_u8(
                t_8.p(),
                {
                    get_registration_with_fixture::<ModuleGenerationTest, DefaultRegistrationBaseU8Allocator>(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"ModuleGenerationTest".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"TestRevec".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/wasm/module-generation-fuzztest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        171,
                        rt::MemberFn::new(
                            ModuleGenerationTest::test_revec
                                as unsafe fn(*mut ModuleGenerationTest, i32, i32, *const VectorWasmType),
                        ),
                    );
                    t_2.live()
                },
                {
                    tier_mask_domain(t_5.p());
                    t_5.live()
                },
                {
                    debug_mask_domain(t_6.p());
                    t_6.live()
                },
                {
                    wire_bytes_domain(t_7.p());
                    t_7.live()
                },
            );
            t_8.live()
        })
    };
}
