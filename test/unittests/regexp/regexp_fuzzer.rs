// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regexp/regexp-fuzzer.cc

use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::{vector_JsType, vector_u16};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::Use;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::common::globals::allocation_type;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::objects::Object;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::regexp::regexp::RegExp;
use crate::src::regexp::regexp_flags::{Flag, flag};
use crate::test_::unittests::regexp::regexp_grammar::InPatternGrammar;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithContextMixin, WithDefaultPlatformMixin};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    Arbitrary_u16, Arbitrary_u8, BitFlagCombinationOf_Flag, ContainerOf_vector_u16_0b78, ContainerOf_vector_u16_5646,
    ContainerOf_vector_u16_ArbitraryImpl_u16, ContainerOf_vector_u8_9783, ContainerOf_vector_u8_ArbitraryImpl_u8,
    ContainerOf_vector_u8_f342, Filter_30de, InRange_i8, Just_i8, Just_vector_u16, Just_vector_u8, Map_Lambda_4254,
    Map_Lambda_a096, Map_Lambda_af77, OneOf_097b, OneOf_4c51, OneOf_8c3d, OneOf_InRangeImpl_i8_ElementOfImpl_i8,
    PrintableAsciiChar, internal_no_adl_Map_Lambda_InRangeImpl_i8_Lambda_InRangeImpl_i8_743_3d580,
    internal_no_adl_Map_Lambda_InRangeImpl_i8_Lambda_InRangeImpl_i8_743_e2522,
};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter_TestWithContext_c75b, GoogleTestFixtureAdapter_TestWithContext_c75b_vtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl_Flag;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ContainerOfImplBase_0466, ContainerOfImplBase_128c, ContainerOfImplBase_4c38, ContainerOfImplBase_911b,
    ContainerOfImplBase_c3e7, ContainerOfImplBase_d4a7, SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16,
    SequenceContainerOfImpl_vector_u16_fa3a, SequenceContainerOfImpl_vector_u16_fd77,
    SequenceContainerOfImpl_vector_u8_7bbb, SequenceContainerOfImpl_vector_u8_8317,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase_35d0, DomainBase_FilterImpl_Flags_f0f9, DomainBase_e16f,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::InGrammarImpl_PatternNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl_Lambda_06ff, MapImpl_Lambda_1679, MapImpl_Lambda_3ac6, internal_MapImpl_Lambda_InRangeImpl_i8_69b67,
    internal_MapImpl_Lambda_InRangeImpl_i8_ff510,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImpl_2674, OneOfImpl_9a48, OneOfImpl_9ab7, OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixture_vtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBase_string_Flags_vector_u16, DefaultRegistrationBase_string_Flags_vector_u8,
    GetRegistrationWithFixture, Registration_181a, Registration_8b3c, Registration_a721, Registration_e905,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, Test_Setup_should_be_spelled_SetUp};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest<T> {
    pub base_TestWithContext: WithContextMixin<TestWithIsolate>,
    pub context_: Local<Context>,
    pub isolate_: *mut Isolate,
    pub i_isolate_: *mut crate::src::execution::isolate::Isolate,
    pub factory_: *mut Factory,
    pub base_PerFuzzTestFixture: PerFuzzTestFixture,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest_vtable<T> {
    pub destroy: unsafe fn(*mut RegExpTest<T>),
    pub delete: unsafe fn(*mut RegExpTest<T>),
    pub SetUp: unsafe fn(*mut RegExpTest<T>),
    pub TearDown: unsafe fn(*mut RegExpTest<T>),
    pub TestBody: unsafe fn(*mut RegExpTest<T>),
    pub Setup: unsafe fn(*mut RegExpTest<T>) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub CreateString: unsafe fn(*mut RegExpTest<T>, base_Vector_d161b<T>) -> Handle<String_>,
}

pub static RegExpTest_u8_VTABLE: rt::Const<(
    rt::VTableOf<RegExpTest_vtable<u8>, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(RegExpTest<u8>, base_PerFuzzTestFixture) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpTest_vtable::<u8> {
            destroy: RegExpTest::<u8>::local_dtor_30500,
            delete: |p0| unsafe {
                RegExpTest::<u8>::local_dtor_30500(p0);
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
            CreateString: |p0, p1| rt::pure_virtual(),
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(RegExpTest<u8>, base_PerFuzzTestFixture) as isize),
            -(offset_of!(RegExpTest<u8>, base_PerFuzzTestFixture) as isize),
            -(offset_of!(RegExpTest<u8>, base_PerFuzzTestFixture) as isize),
        ],
        offset_to_top: -(offset_of!(RegExpTest<u8>, base_PerFuzzTestFixture) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                RegExpTest::<u8>::local_dtor_30500(
                    (p0 as *mut u8).sub(offset_of!(RegExpTest<u8>, base_PerFuzzTestFixture)) as *mut RegExpTest<u8>,
                )
            },
            delete: |p0| unsafe {
                RegExpTest::<u8>::local_dtor_30500(
                    (p0 as *mut u8).sub(offset_of!(RegExpTest<u8>, base_PerFuzzTestFixture)) as *mut RegExpTest<u8>,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(RegExpTest<u8>, base_PerFuzzTestFixture)) as *mut rt::c_void
                );
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
        },
    },
));

static RegExpTest_u8_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapter_TestWithContext_c75b_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [120],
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
        offsets: [-120, -120, -120],
        offset_to_top: -120,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::dtor(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::dtor(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                );
                rt::operator_delete((p0 as *mut u8).sub(120) as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
        },
    },
));
pub static RegExpTest_u8_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const RegExpTest_u8_VTABLE.0.0.slots as *const rt::Table,
    &raw const RegExpTest_u8_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const RegExpTest_u8_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const RegExpTest_u8_VTABLE.0.1.slots as *const rt::Table,
]);

pub static RegExpTest_u16_VTABLE: rt::Const<(
    rt::VTableOf<RegExpTest_vtable<u16>, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(RegExpTest<u16>, base_PerFuzzTestFixture) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpTest_vtable::<u16> {
            destroy: RegExpTest::<u16>::local_dtor_6bd32,
            delete: |p0| unsafe {
                RegExpTest::<u16>::local_dtor_6bd32(p0);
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
            CreateString: |p0, p1| rt::pure_virtual(),
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(RegExpTest<u16>, base_PerFuzzTestFixture) as isize),
            -(offset_of!(RegExpTest<u16>, base_PerFuzzTestFixture) as isize),
            -(offset_of!(RegExpTest<u16>, base_PerFuzzTestFixture) as isize),
        ],
        offset_to_top: -(offset_of!(RegExpTest<u16>, base_PerFuzzTestFixture) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                RegExpTest::<u16>::local_dtor_6bd32(
                    (p0 as *mut u8).sub(offset_of!(RegExpTest<u16>, base_PerFuzzTestFixture)) as *mut RegExpTest<u16>,
                )
            },
            delete: |p0| unsafe {
                RegExpTest::<u16>::local_dtor_6bd32(
                    (p0 as *mut u8).sub(offset_of!(RegExpTest<u16>, base_PerFuzzTestFixture)) as *mut RegExpTest<u16>,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(RegExpTest<u16>, base_PerFuzzTestFixture)) as *mut rt::c_void
                );
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
        },
    },
));

static RegExpTest_u16_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapter_TestWithContext_c75b_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [120],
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
        offsets: [-120, -120, -120],
        offset_to_top: -120,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::dtor(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::dtor(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                );
                rt::operator_delete((p0 as *mut u8).sub(120) as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
        },
    },
));
pub static RegExpTest_u16_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const RegExpTest_u16_VTABLE.0.0.slots as *const rt::Table,
    &raw const RegExpTest_u16_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const RegExpTest_u16_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const RegExpTest_u16_VTABLE.0.1.slots as *const rt::Table,
]);

impl<T: Copy> RegExpTest<T> {
    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter_TestWithContext_c75b::ctor_base(
            this as *mut GoogleTestFixtureAdapter_TestWithContext_c75b,
            vtt.add(1),
        );
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        (*this).context_ = WithContextMixin::<TestWithIsolate>::context::<WithDefaultPlatformMixin<Test>>(
            this as *const WithContextMixin<TestWithIsolate>,
        );
        (*this).isolate_ = TestWithIsolate::isolate(this as *const TestWithIsolate);
        (*this).i_isolate_ = (*this).isolate_ as *mut crate::src::execution::isolate::Isolate;
        (*this).factory_ = crate::src::execution::isolate::Isolate::factory((*this).i_isolate_);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).expose_gc, true);
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter_TestWithContext_c75b::dtor_base(
            this as *mut GoogleTestFixtureAdapter_TestWithContext_c75b,
            vtt.add(1),
        );
    }

    pub unsafe fn Test(this: *mut Self, regexp: DirectHandle<JSRegExp>, subject: DirectHandle<String_>) {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, (*this).isolate_);
        let _try_catch = rt::guard(try_catch);
        // Exceptions will be swallowed by the try/catch above.
        let unused_tmp_array_for_use_macro: [Use; 1] =
            [Use::new::<MaybeDirectHandle<Object>>(&mut RegExp::Exec_Single(
                (*this).i_isolate_,
                regexp,
                subject,
                0,
                RegExpMatchInfo::New((*this).i_isolate_, 2, allocation_type::kYoung),
            ))];
    }
}

impl RegExpTest<u8> {
    #[inline]
    pub unsafe fn local_dtor_30500(this: *mut Self) {
        Self::dtor_base(this, RegExpTest_u8_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::dtor(
            (this as *mut u8).add(offset_of!(Self, base_PerFuzzTestFixture)) as *mut PerFuzzTestFixture
        );
    }

    pub unsafe fn RunRegExp(
        this: *mut Self,
        regexp_input: *const basic_string<i8>,
        flags: *const Flags<i32>,
        test_input: *const vector_JsType,
    ) {
        rt::check!(
            !crate::src::execution::isolate::Isolate::has_exception((*this).i_isolate_),
            V8_Fatal,
            c"!i_isolate_->has_exception()"
        );
        if <basic_string<i8>>::__Cr_size_const_a6eef(regexp_input) > 2147483647 {
            return;
        }
        // Convert input string.
        let maybe_source = MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(Factory::NewStringFromUtf8(
            (*this).factory_,
            <basic_string<i8>>::to_string_view(regexp_input),
            allocation_type::kYoung,
        ));
        let mut source = DirectHandle::<String_>::new();
        if !maybe_source.internal_ToHandle_T_const_282_87837(&raw mut source) {
            crate::src::execution::isolate::Isolate::clear_exception((*this).i_isolate_);
            return;
        }
        // Create regexp.
        let mut regexp = DirectHandle::<JSRegExp>::new();
        {
            rt::check!(
                !crate::src::execution::isolate::Isolate::has_exception((*this).i_isolate_),
                V8_Fatal,
                c"!i_isolate_->has_exception()"
            );
            rt::local!(try_catch_inner, TryCatch);
            TryCatch::ctor(try_catch_inner, (*this).isolate_);
            let _try_catch_inner = rt::guard(try_catch_inner);
            let maybe_regexp = JSRegExp::New(
                (*this).i_isolate_,
                source,
                JSRegExp::AsJSRegExpFlags(*flags),
                /* backtrack_limit */ 1000000,
            );
            if !maybe_regexp.internal_ToHandle_T_const_282_87837(&raw mut regexp) {
                crate::src::execution::isolate::Isolate::clear_exception((*this).i_isolate_);
                return;
            }
        }
        // Convert input bytes for the subject string.
        let subject: Handle<String_> = RegExpOneByteTest::CreateString(
            this as *mut RegExpOneByteTest,
            base_Vector_d161b::<u8>::new_T_usize(
                vector_JsType::data_const(test_input),
                vector_JsType::size(test_input),
            ),
        );
        // Test the regexp on the subject, itself and an empty string.
        Self::Test(this, regexp, DirectHandle::<String_>::internal_new_T_674_f08ef(subject));
        Self::Test(this, regexp, source);
        Self::Test(
            this,
            regexp,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47((*this).factory_ as *mut FactoryBase<Factory>),
            ),
        );
        Isolate::RequestGarbageCollectionForTesting((*this).isolate_, Isolate::kFullGarbageCollection);
        rt::check!(
            !crate::src::execution::isolate::Isolate::has_exception((*this).i_isolate_),
            V8_Fatal,
            c"!i_isolate_->has_exception()"
        );
    }
}

impl RegExpTest<u16> {
    #[inline]
    pub unsafe fn local_dtor_6bd32(this: *mut Self) {
        Self::dtor_base(this, RegExpTest_u16_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::dtor(
            (this as *mut u8).add(offset_of!(Self, base_PerFuzzTestFixture)) as *mut PerFuzzTestFixture
        );
    }

    pub unsafe fn RunRegExp_vector_u16_ref(
        this: *mut Self,
        regexp_input: *const basic_string<i8>,
        flags: *const Flags<i32>,
        test_input: *const vector_u16,
    ) {
        rt::check!(
            !crate::src::execution::isolate::Isolate::has_exception((*this).i_isolate_),
            V8_Fatal,
            c"!i_isolate_->has_exception()"
        );
        if <basic_string<i8>>::__Cr_size_const_a6eef(regexp_input) > 2147483647 {
            return;
        }
        // Convert input string.
        let maybe_source = MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(Factory::NewStringFromUtf8(
            (*this).factory_,
            <basic_string<i8>>::to_string_view(regexp_input),
            allocation_type::kYoung,
        ));
        let mut source = DirectHandle::<String_>::new();
        if !maybe_source.internal_ToHandle_T_const_282_87837(&raw mut source) {
            crate::src::execution::isolate::Isolate::clear_exception((*this).i_isolate_);
            return;
        }
        // Create regexp.
        let mut regexp = DirectHandle::<JSRegExp>::new();
        {
            rt::check!(
                !crate::src::execution::isolate::Isolate::has_exception((*this).i_isolate_),
                V8_Fatal,
                c"!i_isolate_->has_exception()"
            );
            rt::local!(try_catch_inner, TryCatch);
            TryCatch::ctor(try_catch_inner, (*this).isolate_);
            let _try_catch_inner = rt::guard(try_catch_inner);
            let maybe_regexp = JSRegExp::New(
                (*this).i_isolate_,
                source,
                JSRegExp::AsJSRegExpFlags(*flags),
                /* backtrack_limit */ 1000000,
            );
            if !maybe_regexp.internal_ToHandle_T_const_282_87837(&raw mut regexp) {
                crate::src::execution::isolate::Isolate::clear_exception((*this).i_isolate_);
                return;
            }
        }
        // Convert input bytes for the subject string.
        let subject: Handle<String_> = RegExpTwoByteTest::CreateString(
            this as *mut RegExpTwoByteTest,
            base_Vector_d161b::<u16>::new_T_usize(vector_u16::data_const(test_input), vector_u16::size(test_input)),
        );
        // Test the regexp on the subject, itself and an empty string.
        Self::Test(this, regexp, DirectHandle::<String_>::internal_new_T_674_f08ef(subject));
        Self::Test(this, regexp, source);
        Self::Test(
            this,
            regexp,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47((*this).factory_ as *mut FactoryBase<Factory>),
            ),
        );
        Isolate::RequestGarbageCollectionForTesting((*this).isolate_, Isolate::kFullGarbageCollection);
        rt::check!(
            !crate::src::execution::isolate::Isolate::has_exception((*this).i_isolate_),
            V8_Fatal,
            c"!i_isolate_->has_exception()"
        );
    }
}

/// Domain over all combinations of regexp flags.
pub unsafe fn ArbitraryFlags(ret: *mut Domain<Flags<i32>>) {
    // The unicode and unicode_sets bits are incompatible.
    rt::local!(bits_supporting_unicode, BitFlagCombinationOfImpl_Flag);
    BitFlagCombinationOf_Flag(
        bits_supporting_unicode,
        initializer_list::<i32> {
            __begin_: &[
                flag::kHasIndices,
                flag::kGlobal,
                flag::kIgnoreCase,
                flag::kMultiline,
                flag::kSticky,
                flag::kUnicode,
                flag::kDotAll,
            ] as *const [Flag; 7] as *const Flag,
            __size_: 7,
        },
    );
    let _bits_supporting_unicode = rt::guard(bits_supporting_unicode);
    rt::local!(bits_supporting_unicode_sets, BitFlagCombinationOfImpl_Flag);
    BitFlagCombinationOf_Flag(
        bits_supporting_unicode_sets,
        initializer_list::<i32> {
            __begin_: &[
                flag::kHasIndices,
                flag::kGlobal,
                flag::kIgnoreCase,
                flag::kMultiline,
                flag::kSticky,
                flag::kUnicodeSets,
                flag::kDotAll,
            ] as *const [Flag; 7] as *const Flag,
            __size_: 7,
        },
    );
    let _bits_supporting_unicode_sets = rt::guard(bits_supporting_unicode_sets);
    rt::local!(bits, OneOfImpl_9ab7);
    {
        rt::temp!(t_1, BitFlagCombinationOfImpl_Flag);
        rt::temp!(t_2, BitFlagCombinationOfImpl_Flag);
        BitFlagCombinationOfImpl_Flag::ctor_BitFlagCombinationOfImpl_Flag_ref(t_1.p(), bits_supporting_unicode);
        OneOf_4c51(bits, t_1.live(), {
            BitFlagCombinationOfImpl_Flag::ctor_BitFlagCombinationOfImpl_Flag_ref(
                t_2.p(),
                bits_supporting_unicode_sets,
            );
            t_2.live()
        });
    }
    let _bits = rt::guard(bits);
    rt::local!(flags, MapImpl_Lambda_1679);
    {
        rt::temp!(t_3, OneOfImpl_9ab7);
        Map_Lambda_4254(flags, ArbitraryFlags_Lambda_54 { _empty: 0 }, {
            OneOfImpl_9ab7::internal_ctor_OneOfImpl_9ab7_ref_faf07(t_3.p(), bits);
            t_3.live()
        });
    }
    let _flags = rt::guard(flags);
    // Filter out any other incompatibilities.
    *ret = {
        rt::temp!(t_5, MapImpl_Lambda_1679);
        rt::temp!(t_4, FilterImpl<Flags<i32>>);
        Filter_30de(t_4.p(), ArbitraryFlags_Lambda_58 { _empty: 0 }, {
            MapImpl_Lambda_1679::internal_ctor_MapImpl_Lambda_1679_ref_fb030(t_5.p(), flags);
            t_5.live()
        });
        Domain::<Flags<i32>>::new_FilterImpl_Flags_CopyableAny(t_4.live() as *mut DomainBase_FilterImpl_Flags_f0f9)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryFlags_Lambda_54 {
    pub _empty: u8,
}

impl ArbitraryFlags_Lambda_54 {
    #[inline]
    pub unsafe fn call_Flag(this: *const Self, bits: Flag) -> Flags<i32> { <Flags<i32>>::base_new_T_a7beb(bits) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryFlags_Lambda_58 {
    pub _empty: u8,
}

impl ArbitraryFlags_Lambda_58 {
    #[inline]
    pub unsafe fn call(this: *const Self, f: Flags<i32>) -> bool { RegExp::VerifyFlags(f) }
}

/// Domain over bytes for a test string to test regular expressions on.
/// The resulting strings will consist of a fixed example, simple strings
/// of just a, b and space, strings with printable ascii characters and
/// strings with arbitrary characters.
pub unsafe fn ArbitraryBytes_u8(ret: *mut Domain<vector_JsType>, example: *const vector_JsType) {
    let signed_to_unsigned = ArbitraryBytes_Lambda::<u8> { _empty: 0, _of: std::marker::PhantomData };
    rt::local!(just_example, ElementOfImpl<vector_JsType>);
    {
        rt::temp!(t_1, vector_JsType);
        vector_JsType::__Cr_ctor_T_02379(t_1.p(), example);
        Just_vector_u8(just_example, t_1.live());
    }
    let _just_example = rt::guard(just_example);
    rt::local!(simple_char, MapImpl_Lambda_06ff);
    {
        rt::temp!(t_3, InRangeImpl<i8>);
        rt::temp!(t_4, ElementOfImpl<i8>);
        rt::temp!(t_2, OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8);
        OneOf_InRangeImpl_i8_ElementOfImpl_i8(
            t_2.p(),
            {
                InRange_i8(t_3.p(), b'a' as i8, b'b' as i8);
                t_3.live()
            },
            {
                Just_i8(t_4.p(), b' ' as i8);
                t_4.live()
            },
        );
        Map_Lambda_af77(simple_char, signed_to_unsigned, t_2.live());
    }
    let _simple_char = rt::guard(simple_char);
    rt::local!(simple_chars, SequenceContainerOfImpl_vector_u8_8317);
    {
        rt::temp!(t_6, MapImpl_Lambda_06ff);
        rt::temp!(t_5, SequenceContainerOfImpl_vector_u8_8317);
        ContainerOf_vector_u8_f342(t_5.p(), {
            MapImpl_Lambda_06ff::internal_ctor_MapImpl_Lambda_06ff_ref_4b329(t_6.p(), simple_char);
            t_6.live()
        });
        SequenceContainerOfImpl_vector_u8_8317::internal_ctor_SequenceContainerOfImpl_vector_u8_8317_ref_21685(
            simple_chars,
            ContainerOfImplBase_128c::WithMaxSize(t_5.live() as *mut ContainerOfImplBase_128c, 10),
        );
    }
    let _simple_chars = rt::guard(simple_chars);
    rt::local!(printable_char, internal_MapImpl_Lambda_InRangeImpl_i8_69b67);
    {
        rt::temp!(t_7, InRangeImpl<i8>);
        PrintableAsciiChar(t_7.p());
        internal_no_adl_Map_Lambda_InRangeImpl_i8_Lambda_InRangeImpl_i8_743_e2522(
            printable_char,
            signed_to_unsigned,
            t_7.live(),
        );
    }
    let _printable_char = rt::guard(printable_char);
    rt::local!(printable_chars, SequenceContainerOfImpl_vector_u8_7bbb);
    {
        rt::temp!(t_9, internal_MapImpl_Lambda_InRangeImpl_i8_69b67);
        rt::temp!(t_8, SequenceContainerOfImpl_vector_u8_7bbb);
        ContainerOf_vector_u8_9783(t_8.p(), {
            internal_MapImpl_Lambda_InRangeImpl_i8_69b67::internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_9b115(
                t_9.p(),
                printable_char,
            );
            t_9.live()
        });
        SequenceContainerOfImpl_vector_u8_7bbb::internal_ctor_SequenceContainerOfImpl_vector_u8_7bbb_ref_3bdf6(
            printable_chars,
            ContainerOfImplBase_d4a7::WithMaxSize(t_8.live() as *mut ContainerOfImplBase_d4a7, 10),
        );
    }
    let _printable_chars = rt::guard(printable_chars);
    rt::local!(arbitrary_chars, SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8);
    {
        rt::temp!(t_11, ArbitraryImpl<u8>);
        rt::temp!(t_10, SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8);
        ContainerOf_vector_u8_ArbitraryImpl_u8(t_10.p(), {
            Arbitrary_u8(t_11.p());
            t_11.live()
        });
        SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8::internal_ctor_SequenceContainerOfImpl_vector_u8_ArbitraryImpl_f0125(arbitrary_chars, ContainerOfImplBase_911b::WithMaxSize(t_10.live() as *mut ContainerOfImplBase_911b, 10));
    }
    let _arbitrary_chars = rt::guard(arbitrary_chars);
    *ret = {
        rt::temp!(t_13, ElementOfImpl<vector_JsType>);
        rt::temp!(t_14, SequenceContainerOfImpl_vector_u8_8317);
        rt::temp!(t_15, SequenceContainerOfImpl_vector_u8_7bbb);
        rt::temp!(t_16, SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8);
        rt::temp!(t_12, OneOfImpl_9a48);
        OneOf_8c3d(
            t_12.p(),
            {
                <ElementOfImpl<vector_JsType>>::ctor_ElementOfImpl_vector_u8_ref(t_13.p(), just_example);
                t_13.live()
            },
            {
                SequenceContainerOfImpl_vector_u8_8317::internal_ctor_SequenceContainerOfImpl_vector_u8_8317_ref_21685(
                    t_14.p(),
                    simple_chars,
                );
                t_14.live()
            },
            {
                SequenceContainerOfImpl_vector_u8_7bbb::internal_ctor_SequenceContainerOfImpl_vector_u8_7bbb_ref_3bdf6(
                    t_15.p(),
                    printable_chars,
                );
                t_15.live()
            },
            {
                SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8::internal_ctor_SequenceContainerOfImpl_vector_u8_ArbitraryImpl_f0125(t_16.p(), arbitrary_chars);
                t_16.live()
            },
        );
        Domain::<vector_JsType>::new_9040(t_12.live() as *mut DomainBase_35d0)
    };
}

pub unsafe fn ArbitraryBytes_u16(ret: *mut Domain<vector_u16>, example: *const vector_u16) {
    let signed_to_unsigned = ArbitraryBytes_Lambda::<u16> { _empty: 0, _of: std::marker::PhantomData };
    rt::local!(just_example, ElementOfImpl<vector_u16>);
    {
        rt::temp!(t_1, vector_u16);
        vector_u16::__Cr_ctor_T_b7b0f(t_1.p(), example);
        Just_vector_u16(just_example, t_1.live());
    }
    let _just_example = rt::guard(just_example);
    rt::local!(simple_char, MapImpl_Lambda_3ac6);
    {
        rt::temp!(t_3, InRangeImpl<i8>);
        rt::temp!(t_4, ElementOfImpl<i8>);
        rt::temp!(t_2, OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8);
        OneOf_InRangeImpl_i8_ElementOfImpl_i8(
            t_2.p(),
            {
                InRange_i8(t_3.p(), b'a' as i8, b'b' as i8);
                t_3.live()
            },
            {
                Just_i8(t_4.p(), b' ' as i8);
                t_4.live()
            },
        );
        Map_Lambda_a096(simple_char, signed_to_unsigned, t_2.live());
    }
    let _simple_char = rt::guard(simple_char);
    rt::local!(simple_chars, SequenceContainerOfImpl_vector_u16_fa3a);
    {
        rt::temp!(t_6, MapImpl_Lambda_3ac6);
        rt::temp!(t_5, SequenceContainerOfImpl_vector_u16_fa3a);
        ContainerOf_vector_u16_5646(t_5.p(), {
            MapImpl_Lambda_3ac6::internal_ctor_MapImpl_Lambda_3ac6_ref_d82d2(t_6.p(), simple_char);
            t_6.live()
        });
        SequenceContainerOfImpl_vector_u16_fa3a::internal_ctor_SequenceContainerOfImpl_vector_u16_fa3a_ref_ec5f5(
            simple_chars,
            ContainerOfImplBase_0466::WithMaxSize(t_5.live() as *mut ContainerOfImplBase_0466, 10),
        );
    }
    let _simple_chars = rt::guard(simple_chars);
    rt::local!(printable_char, internal_MapImpl_Lambda_InRangeImpl_i8_ff510);
    {
        rt::temp!(t_7, InRangeImpl<i8>);
        PrintableAsciiChar(t_7.p());
        internal_no_adl_Map_Lambda_InRangeImpl_i8_Lambda_InRangeImpl_i8_743_3d580(
            printable_char,
            signed_to_unsigned,
            t_7.live(),
        );
    }
    let _printable_char = rt::guard(printable_char);
    rt::local!(printable_chars, SequenceContainerOfImpl_vector_u16_fd77);
    {
        rt::temp!(t_9, internal_MapImpl_Lambda_InRangeImpl_i8_ff510);
        rt::temp!(t_8, SequenceContainerOfImpl_vector_u16_fd77);
        ContainerOf_vector_u16_0b78(t_8.p(), {
            internal_MapImpl_Lambda_InRangeImpl_i8_ff510::internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_8fd4b(
                t_9.p(),
                printable_char,
            );
            t_9.live()
        });
        SequenceContainerOfImpl_vector_u16_fd77::internal_ctor_SequenceContainerOfImpl_vector_u16_fd77_ref_5e12a(
            printable_chars,
            ContainerOfImplBase_4c38::WithMaxSize(t_8.live() as *mut ContainerOfImplBase_4c38, 10),
        );
    }
    let _printable_chars = rt::guard(printable_chars);
    rt::local!(arbitrary_chars, SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16);
    {
        rt::temp!(t_11, ArbitraryImpl<u16>);
        rt::temp!(t_10, SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16);
        ContainerOf_vector_u16_ArbitraryImpl_u16(t_10.p(), {
            Arbitrary_u16(t_11.p());
            t_11.live()
        });
        SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16::internal_ctor_SequenceContainerOfImpl_vector_u16_ArbitraryImp_b6304(arbitrary_chars, ContainerOfImplBase_c3e7::WithMaxSize(t_10.live() as *mut ContainerOfImplBase_c3e7, 10));
    }
    let _arbitrary_chars = rt::guard(arbitrary_chars);
    *ret = {
        rt::temp!(t_13, ElementOfImpl<vector_u16>);
        rt::temp!(t_14, SequenceContainerOfImpl_vector_u16_fa3a);
        rt::temp!(t_15, SequenceContainerOfImpl_vector_u16_fd77);
        rt::temp!(t_16, SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16);
        rt::temp!(t_12, OneOfImpl_2674);
        OneOf_097b(
            t_12.p(),
            {
                <ElementOfImpl<vector_u16>>::ctor_ElementOfImpl_vector_u16_ref(t_13.p(), just_example);
                t_13.live()
            },
            {
                SequenceContainerOfImpl_vector_u16_fa3a::internal_ctor_SequenceContainerOfImpl_vector_u16_fa3a_ref_ec5f5(t_14.p(), simple_chars);
                t_14.live()
            },
            {
                SequenceContainerOfImpl_vector_u16_fd77::internal_ctor_SequenceContainerOfImpl_vector_u16_fd77_ref_5e12a(t_15.p(), printable_chars);
                t_15.live()
            },
            {
                SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16::internal_ctor_SequenceContainerOfImpl_vector_u16_ArbitraryImp_b6304(t_16.p(), arbitrary_chars);
                t_16.live()
            },
        );
        Domain::<vector_u16>::new_3461(t_12.live() as *mut DomainBase_e16f)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryBytes_Lambda<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl ArbitraryBytes_Lambda<u8> {
    #[inline]
    pub unsafe fn local_call_i8_ref_const_e8a33(this: *const Self, cr: i8) -> u8 { cr as u8 }
}

impl ArbitraryBytes_Lambda<u16> {
    #[inline]
    pub unsafe fn local_call_i8_ref_const_1ec20(this: *const Self, cr: i8) -> u16 { cr as u16 }
}

pub unsafe fn ArbitraryOneBytes(ret: *mut Domain<vector_JsType>) {
    {
        let mut t_2 = rt::room!([u8; 6]);
        rt::temp!(t_1, vector_JsType);
        vector_JsType::__Cr_ctor_T_25fe7(
            t_1.p(),
            initializer_list::<u8> {
                __begin_: {
                    t_2 = [b'f', b'o', b'o', b'b', b'a', b'r'];
                    &raw const t_2
                } as *const u8,
                __size_: 6,
            },
        );
        ArbitraryBytes_u8(ret, t_1.live());
    }
}

pub unsafe fn ArbitraryTwoBytes(ret: *mut Domain<vector_u16>) {
    {
        let mut t_2 = rt::room!([u16; 6]);
        rt::temp!(t_1, vector_u16);
        vector_u16::__Cr_ctor_T_494ed(
            t_1.p(),
            initializer_list::<u16> {
                __begin_: {
                    t_2 = [b'f' as u16, 0xD83D, 0xDCA9, b'b' as u16, b'a' as u16, 0x2603];
                    &raw const t_2
                } as *const u16,
                __size_: 6,
            },
        );
        ArbitraryBytes_u16(ret, t_1.live());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpOneByteTest {
    pub base_TestWithContext: WithContextMixin<TestWithIsolate>,
    pub context_: Local<Context>,
    pub isolate_: *mut Isolate,
    pub i_isolate_: *mut crate::src::execution::isolate::Isolate,
    pub factory_: *mut Factory,
    pub base_PerFuzzTestFixture: PerFuzzTestFixture,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpOneByteTest_vtable {
    pub destroy: unsafe fn(*mut RegExpOneByteTest),
    pub delete: unsafe fn(*mut RegExpOneByteTest),
    pub SetUp: unsafe fn(*mut RegExpOneByteTest),
    pub TearDown: unsafe fn(*mut RegExpOneByteTest),
    pub TestBody: unsafe fn(*mut RegExpOneByteTest),
    pub Setup: unsafe fn(*mut RegExpOneByteTest) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub CreateString: unsafe fn(*mut RegExpOneByteTest, base_Vector_d161b<u8>) -> Handle<String_>,
}

pub static RegExpOneByteTest_VTABLE: rt::Const<(
    rt::VTableOf<RegExpOneByteTest_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(RegExpOneByteTest, base_PerFuzzTestFixture) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpOneByteTest_vtable {
            destroy: RegExpOneByteTest::dtor,
            delete: |p0| unsafe {
                RegExpOneByteTest::dtor(p0);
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
            CreateString: RegExpOneByteTest::CreateString,
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(RegExpOneByteTest, base_PerFuzzTestFixture) as isize),
            -(offset_of!(RegExpOneByteTest, base_PerFuzzTestFixture) as isize),
            -(offset_of!(RegExpOneByteTest, base_PerFuzzTestFixture) as isize),
        ],
        offset_to_top: -(offset_of!(RegExpOneByteTest, base_PerFuzzTestFixture) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                RegExpOneByteTest::dtor((p0 as *mut u8).sub(offset_of!(RegExpOneByteTest, base_PerFuzzTestFixture))
                    as *mut RegExpOneByteTest)
            },
            delete: |p0| unsafe {
                RegExpOneByteTest::dtor((p0 as *mut u8).sub(offset_of!(RegExpOneByteTest, base_PerFuzzTestFixture))
                    as *mut RegExpOneByteTest);
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(RegExpOneByteTest, base_PerFuzzTestFixture)) as *mut rt::c_void
                );
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
        },
    },
));

static RegExpOneByteTest_VTT_TABLES: rt::Const<(
    rt::VTableOf<RegExpTest_vtable<u8>, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
    rt::VTableOf<GoogleTestFixtureAdapter_TestWithContext_c75b_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [120],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpTest_vtable::<u8> {
            destroy: RegExpTest::<u8>::local_dtor_30500,
            delete: |p0| unsafe {
                RegExpTest::<u8>::local_dtor_30500(p0);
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
            CreateString: |p0, p1| rt::pure_virtual(),
        },
    },
    rt::VTableOf {
        offsets: [-120, -120, -120],
        offset_to_top: -120,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                RegExpTest::<u8>::local_dtor_30500(
                    (p0 as *mut u8).sub(offset_of!(RegExpTest<u8>, base_PerFuzzTestFixture)) as *mut RegExpTest<u8>,
                )
            },
            delete: |p0| unsafe {
                RegExpTest::<u8>::local_dtor_30500(
                    (p0 as *mut u8).sub(offset_of!(RegExpTest<u8>, base_PerFuzzTestFixture)) as *mut RegExpTest<u8>,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(RegExpTest<u8>, base_PerFuzzTestFixture)) as *mut rt::c_void
                );
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
        },
    },
    rt::VTableOf {
        offsets: [120],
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
        offsets: [-120, -120, -120],
        offset_to_top: -120,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::dtor(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::dtor(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                );
                rt::operator_delete((p0 as *mut u8).sub(120) as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
        },
    },
));
pub static RegExpOneByteTest_VTT: rt::Const<[*const rt::Table; 6]> = rt::Const::new([
    &raw const RegExpOneByteTest_VTABLE.0.0.slots as *const rt::Table,
    &raw const RegExpOneByteTest_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const RegExpOneByteTest_VTT_TABLES.0.2.slots as *const rt::Table,
    &raw const RegExpOneByteTest_VTT_TABLES.0.3.slots as *const rt::Table,
    &raw const RegExpOneByteTest_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const RegExpOneByteTest_VTABLE.0.1.slots as *const rt::Table,
]);

impl RegExpOneByteTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *((this as *mut u8).add(offset_of!(Self, base_PerFuzzTestFixture)) as *mut PerFuzzTestFixture) =
            PerFuzzTestFixture::new();
        Self::ctor_base(this, RegExpOneByteTest_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        RegExpTest::<u8>::ctor_base(this as *mut RegExpTest<u8>, vtt.add(1));
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, RegExpOneByteTest_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::dtor(
            (this as *mut u8).add(offset_of!(Self, base_PerFuzzTestFixture)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        RegExpTest::<u8>::dtor_base(this as *mut RegExpTest<u8>, vtt.add(1));
    }

    #[inline]
    pub unsafe fn CreateString(this: *mut Self, test_input: base_Vector_d161b<u8>) -> Handle<String_> {
        FactoryBase::<Factory>::internal_NewStringFromOneByte_Vector_const_u8_AllocationType_8cc15(
            (*this).factory_ as *mut FactoryBase<Factory>,
            test_input,
            allocation_type::kYoung,
        )
        .ToHandleChecked()
    }
}

pub static fuzztest_reg___RegExpOneByteTest___RunRegExp: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg___RegExpOneByteTest___RunRegExp() {
    _ = {
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_2, Registration_8b3c);
        rt::temp!(t_6, InGrammarImpl_PatternNode);
        rt::temp!(t_7, Domain<Flags<i32>>);
        rt::temp!(t_8, Domain<vector_JsType>);
        rt::temp!(t_1, Registration_181a);
        *RegistrationToken::op_assign_f337(&mut RegistrationToken { _empty: 0 }, {
            Registration_8b3c::WithDomains_0d0b(
                t_1.p(),
                {
                    GetRegistrationWithFixture::<RegExpOneByteTest, DefaultRegistrationBase_string_Flags_vector_u8>(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"RegExpOneByteTest".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(t_4.p(), c"RunRegExp".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_4.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(
                                t_5.p(),
                                c"../../test/unittests/regexp/regexp-fuzzer.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_5.live()
                        },
                        162,
                        rt::MemberFn::new(
                            RegExpTest::<u8>::RunRegExp
                                as unsafe fn(
                                    *mut RegExpTest<u8>,
                                    *const basic_string<i8>,
                                    *const Flags<i32>,
                                    *const vector_JsType,
                                ),
                        ),
                    );
                    t_2.live()
                },
                {
                    InPatternGrammar(t_6.p());
                    t_6.live()
                },
                {
                    ArbitraryFlags(t_7.p());
                    t_7.live()
                },
                {
                    ArbitraryOneBytes(t_8.p());
                    t_8.live()
                },
            );
            t_1.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTwoByteTest {
    pub base_TestWithContext: WithContextMixin<TestWithIsolate>,
    pub context_: Local<Context>,
    pub isolate_: *mut Isolate,
    pub i_isolate_: *mut crate::src::execution::isolate::Isolate,
    pub factory_: *mut Factory,
    pub base_PerFuzzTestFixture: PerFuzzTestFixture,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTwoByteTest_vtable {
    pub destroy: unsafe fn(*mut RegExpTwoByteTest),
    pub delete: unsafe fn(*mut RegExpTwoByteTest),
    pub SetUp: unsafe fn(*mut RegExpTwoByteTest),
    pub TearDown: unsafe fn(*mut RegExpTwoByteTest),
    pub TestBody: unsafe fn(*mut RegExpTwoByteTest),
    pub Setup: unsafe fn(*mut RegExpTwoByteTest) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub CreateString: unsafe fn(*mut RegExpTwoByteTest, base_Vector_d161b<u16>) -> Handle<String_>,
}

pub static RegExpTwoByteTest_VTABLE: rt::Const<(
    rt::VTableOf<RegExpTwoByteTest_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(RegExpTwoByteTest, base_PerFuzzTestFixture) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpTwoByteTest_vtable {
            destroy: RegExpTwoByteTest::dtor,
            delete: |p0| unsafe {
                RegExpTwoByteTest::dtor(p0);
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
            CreateString: RegExpTwoByteTest::CreateString,
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(RegExpTwoByteTest, base_PerFuzzTestFixture) as isize),
            -(offset_of!(RegExpTwoByteTest, base_PerFuzzTestFixture) as isize),
            -(offset_of!(RegExpTwoByteTest, base_PerFuzzTestFixture) as isize),
        ],
        offset_to_top: -(offset_of!(RegExpTwoByteTest, base_PerFuzzTestFixture) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                RegExpTwoByteTest::dtor((p0 as *mut u8).sub(offset_of!(RegExpTwoByteTest, base_PerFuzzTestFixture))
                    as *mut RegExpTwoByteTest)
            },
            delete: |p0| unsafe {
                RegExpTwoByteTest::dtor((p0 as *mut u8).sub(offset_of!(RegExpTwoByteTest, base_PerFuzzTestFixture))
                    as *mut RegExpTwoByteTest);
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(RegExpTwoByteTest, base_PerFuzzTestFixture)) as *mut rt::c_void
                );
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
        },
    },
));

static RegExpTwoByteTest_VTT_TABLES: rt::Const<(
    rt::VTableOf<RegExpTest_vtable<u16>, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
    rt::VTableOf<GoogleTestFixtureAdapter_TestWithContext_c75b_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [120],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpTest_vtable::<u16> {
            destroy: RegExpTest::<u16>::local_dtor_6bd32,
            delete: |p0| unsafe {
                RegExpTest::<u16>::local_dtor_6bd32(p0);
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
            CreateString: |p0, p1| rt::pure_virtual(),
        },
    },
    rt::VTableOf {
        offsets: [-120, -120, -120],
        offset_to_top: -120,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                RegExpTest::<u16>::local_dtor_6bd32(
                    (p0 as *mut u8).sub(offset_of!(RegExpTest<u16>, base_PerFuzzTestFixture)) as *mut RegExpTest<u16>,
                )
            },
            delete: |p0| unsafe {
                RegExpTest::<u16>::local_dtor_6bd32(
                    (p0 as *mut u8).sub(offset_of!(RegExpTest<u16>, base_PerFuzzTestFixture)) as *mut RegExpTest<u16>,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(RegExpTest<u16>, base_PerFuzzTestFixture)) as *mut rt::c_void
                );
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
        },
    },
    rt::VTableOf {
        offsets: [120],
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
        offsets: [-120, -120, -120],
        offset_to_top: -120,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::dtor(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::dtor(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                );
                rt::operator_delete((p0 as *mut u8).sub(120) as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
        },
    },
));
pub static RegExpTwoByteTest_VTT: rt::Const<[*const rt::Table; 6]> = rt::Const::new([
    &raw const RegExpTwoByteTest_VTABLE.0.0.slots as *const rt::Table,
    &raw const RegExpTwoByteTest_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const RegExpTwoByteTest_VTT_TABLES.0.2.slots as *const rt::Table,
    &raw const RegExpTwoByteTest_VTT_TABLES.0.3.slots as *const rt::Table,
    &raw const RegExpTwoByteTest_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const RegExpTwoByteTest_VTABLE.0.1.slots as *const rt::Table,
]);

impl RegExpTwoByteTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *((this as *mut u8).add(offset_of!(Self, base_PerFuzzTestFixture)) as *mut PerFuzzTestFixture) =
            PerFuzzTestFixture::new();
        Self::ctor_base(this, RegExpTwoByteTest_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        RegExpTest::<u16>::ctor_base(this as *mut RegExpTest<u16>, vtt.add(1));
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, RegExpTwoByteTest_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::dtor(
            (this as *mut u8).add(offset_of!(Self, base_PerFuzzTestFixture)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        RegExpTest::<u16>::dtor_base(this as *mut RegExpTest<u16>, vtt.add(1));
    }

    #[inline]
    pub unsafe fn CreateString(this: *mut Self, test_input: base_Vector_d161b<u16>) -> Handle<String_> {
        Factory::NewStringFromTwoByte((*this).factory_, test_input, allocation_type::kYoung).ToHandleChecked()
    }
}

pub static fuzztest_reg___RegExpTwoByteTest___RunRegExp: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg___RegExpTwoByteTest___RunRegExp() {
    _ = {
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_2, Registration_e905);
        rt::temp!(t_6, InGrammarImpl_PatternNode);
        rt::temp!(t_7, Domain<Flags<i32>>);
        rt::temp!(t_8, Domain<vector_u16>);
        rt::temp!(t_1, Registration_a721);
        *RegistrationToken::op_assign_7315(&mut RegistrationToken { _empty: 0 }, {
            Registration_e905::WithDomains_d7a7(
                t_1.p(),
                {
                    GetRegistrationWithFixture::<RegExpTwoByteTest, DefaultRegistrationBase_string_Flags_vector_u16>(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"RegExpTwoByteTest".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(t_4.p(), c"RunRegExp".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_4.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(
                                t_5.p(),
                                c"../../test/unittests/regexp/regexp-fuzzer.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_5.live()
                        },
                        174,
                        rt::MemberFn::new(
                            RegExpTest::<u16>::RunRegExp_vector_u16_ref
                                as unsafe fn(
                                    *mut RegExpTest<u16>,
                                    *const basic_string<i8>,
                                    *const Flags<i32>,
                                    *const vector_u16,
                                ),
                        ),
                    );
                    t_2.live()
                },
                {
                    InPatternGrammar(t_6.p());
                    t_6.live()
                },
                {
                    ArbitraryFlags(t_7.p());
                    t_7.live()
                },
                {
                    ArbitraryTwoBytes(t_8.p());
                    t_8.live()
                },
            );
            t_1.live()
        })
    };
}
