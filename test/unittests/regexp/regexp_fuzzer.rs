// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regexp/regexp-fuzzer.cc

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::commands::minimize_command;
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{GarbageCollectionType, Isolate};
use crate::include::v8_local_handle::Local;
use crate::lib::functional;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::functional::{NewCopy, NewMove, __policy_func, __policy_storage};
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::{ListI8TupleAllocator, ListI8VariantTupleAllocator};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{__optional_destruct_base, __optional_move_base, optional_2};
use crate::lib::string::basic_string;
use crate::lib::tuple::{TupleFlagsFlagsU16, TupleFlagsFlagsU8, tuple};
use crate::lib::variant::{VariantElementOfImplCorpusTypeI8, VariantFlag};
use crate::lib::vector::{VectorConstructTransaction, VectorFlags, VectorU16Allocator, VectorWasmType, vector};
use crate::src::base::flags::FlagsPropertyHandlerFlags;
use crate::src::base::logging::check;
use crate::src::base::macros::{Use, use_2};
use crate::src::base::vector::ConstVector;
use crate::src::common::globals::AllocationType;
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::objects::Object;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::string::String;
use crate::src::regexp::regexp::RegExp;
use crate::src::regexp::regexp_flags::{Flag, flag};
use crate::test_::unittests::regexp::regexp_grammar::in_pattern_grammar;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    arbitrary, bit_flag_combination_of, container_of, container_of_vector, filter, in_range, just_2, just_vector, map,
    one_of_2, one_of_i8, one_of_vector_sequence_container_of_impl, printable_ascii_char,
};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapterTestWithContext, GoogleTestFixtureAdapterVtableTestWithContext,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{ArbitraryImpl, New};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ContainerOfImplBase, SequenceContainerOfImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBaseFlags, DomainBaseU16VectorElementOfImplOneOfImpl, DomainBaseU8VectorElementOfImplOneOfImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    Construct, Construct_2, DomainModel, TypedDomainConceptVtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{MapImpl, MapImplFlag};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplFlag, OneOfImplI8, OneOfImplU16, OneOfImplU8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixtureVtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBaseI8CharTraitsU16, DefaultRegistrationBaseI8CharTraitsU8,
    RegistrationStringDefaultRegistrationBaseRegExpOneByteTest,
    RegistrationStringDefaultRegistrationBaseRegExpTwoByteTest,
    RegistrationStringRegistrationWithDomainsBaseRegExpOneByteTest,
    RegistrationStringRegistrationWithDomainsBaseRegExpTwoByteTest, RegistrationWithDomainsBaseI8CharTraitsU16,
    RegistrationWithDomainsBaseI8CharTraitsU8, get_registration_with_fixture,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestSetupShouldBeSpelledSetUp};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestVtable<T> {
    pub base_fixture: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
    pub context: Local<Context>,
    pub isolate: *mut Isolate,
    pub i_isolate: *mut isolate::Isolate,
    pub factory: *mut Factory,
    pub base_instantiation_type: PerFuzzTestFixture,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> RegExpTestVtable<T> {
    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapterTestWithContext::construct_base(
            this as *mut GoogleTestFixtureAdapterTestWithContext,
            vtt.add(1),
        );
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        (*this).context = WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::context(
            this as *const WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        (*this).isolate =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            );
        (*this).i_isolate = (*this).isolate as *mut isolate::Isolate;
        (*this).factory = isolate::Isolate::factory((*this).i_isolate);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).expose_gc, true);
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapterTestWithContext::destroy_base(
            this as *mut GoogleTestFixtureAdapterTestWithContext,
            vtt.add(1),
        );
    }

    pub unsafe fn test(this: *mut Self, regexp: DirectHandle<JSRegExp>, subject: DirectHandle<String>) {
        rt::object!(try_catch = TryCatch::construct((*this).isolate));
        // Exceptions will be swallowed by the try/catch above.
        use_2!(Use::new::<MaybeDirectHandle<Object>>(&mut RegExp::exec_single(
            (*this).i_isolate,
            regexp,
            subject,
            0,
            RegExpMatchInfo::make((*this).i_isolate, 2, AllocationType::Young)
        )));
    }
}

impl RegExpTestVtable<u8> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, REGEXP_TEST_U8_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::destroy(
            (this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture
        );
    }

    pub unsafe fn run_regexp(
        this: *mut Self,
        regexp_input: *const basic_string<i8>,
        flags: *const FlagsPropertyHandlerFlags,
        test_input: *const VectorWasmType,
    ) {
        check!(!isolate::Isolate::has_exception((*this).i_isolate), c"!i_isolate_->has_exception()");
        if <basic_string<i8>>::size(regexp_input) > 2147483647 {
            return;
        }
        // Convert input string.
        let maybe_source = MaybeDirectHandle::<String>::from_maybe_handle(Factory::new_string_from_utf8(
            (*this).factory,
            <basic_string<i8>>::to_string_view(regexp_input),
            AllocationType::Young,
        ));
        let mut source = DirectHandle::<String>::new();
        if !maybe_source.to_handle(&raw mut source) {
            isolate::Isolate::clear_exception((*this).i_isolate);
            return;
        }
        // Create regexp.
        let mut regexp = DirectHandle::<JSRegExp>::new();
        {
            check!(!isolate::Isolate::has_exception((*this).i_isolate), c"!i_isolate_->has_exception()");
            rt::object!(try_catch_inner = TryCatch::construct((*this).isolate));
            let maybe_regexp = JSRegExp::make(
                (*this).i_isolate,
                source,
                JSRegExp::as_js_regexp_flags(*flags),
                /* backtrack_limit */ 1000000,
            );
            if !maybe_regexp.to_handle(&raw mut regexp) {
                isolate::Isolate::clear_exception((*this).i_isolate);
                return;
            }
        }
        // Convert input bytes for the subject string.
        let subject: Handle<String> = RegExpOneByteTest::create_string(
            this as *mut RegExpOneByteTest,
            ConstVector::<u8>::with_data(VectorWasmType::data_const(test_input), VectorWasmType::size(test_input)),
        );
        // Test the regexp on the subject, itself and an empty string.
        Self::test(this, regexp, DirectHandle::<String>::from_handle(subject));
        Self::test(this, regexp, source);
        Self::test(
            this,
            regexp,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                (*this).factory as *mut FactoryBase<Factory>,
            )),
        );
        Isolate::request_garbage_collection_for_testing((*this).isolate, GarbageCollectionType::FullGarbageCollection);
        check!(!isolate::Isolate::has_exception((*this).i_isolate), c"!i_isolate_->has_exception()");
    }
}

impl RegExpTestVtable<u16> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, REGEXP_TEST_U16_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::destroy(
            (this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture
        );
    }

    pub unsafe fn run_regexp(
        this: *mut Self,
        regexp_input: *const basic_string<i8>,
        flags: *const FlagsPropertyHandlerFlags,
        test_input: *const VectorU16Allocator,
    ) {
        check!(!isolate::Isolate::has_exception((*this).i_isolate), c"!i_isolate_->has_exception()");
        if <basic_string<i8>>::size(regexp_input) > 2147483647 {
            return;
        }
        // Convert input string.
        let maybe_source = MaybeDirectHandle::<String>::from_maybe_handle(Factory::new_string_from_utf8(
            (*this).factory,
            <basic_string<i8>>::to_string_view(regexp_input),
            AllocationType::Young,
        ));
        let mut source = DirectHandle::<String>::new();
        if !maybe_source.to_handle(&raw mut source) {
            isolate::Isolate::clear_exception((*this).i_isolate);
            return;
        }
        // Create regexp.
        let mut regexp = DirectHandle::<JSRegExp>::new();
        {
            check!(!isolate::Isolate::has_exception((*this).i_isolate), c"!i_isolate_->has_exception()");
            rt::object!(try_catch_inner = TryCatch::construct((*this).isolate));
            let maybe_regexp = JSRegExp::make(
                (*this).i_isolate,
                source,
                JSRegExp::as_js_regexp_flags(*flags),
                /* backtrack_limit */ 1000000,
            );
            if !maybe_regexp.to_handle(&raw mut regexp) {
                isolate::Isolate::clear_exception((*this).i_isolate);
                return;
            }
        }
        // Convert input bytes for the subject string.
        let subject: Handle<String> = RegExpTwoByteTest::create_string(
            this as *mut RegExpTwoByteTest,
            ConstVector::<u16>::with_data(
                VectorU16Allocator::data_const(test_input),
                VectorU16Allocator::size(test_input),
            ),
        );
        // Test the regexp on the subject, itself and an empty string.
        Self::test(this, regexp, DirectHandle::<String>::from_handle(subject));
        Self::test(this, regexp, source);
        Self::test(
            this,
            regexp,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                (*this).factory as *mut FactoryBase<Factory>,
            )),
        );
        Isolate::request_garbage_collection_for_testing((*this).isolate, GarbageCollectionType::FullGarbageCollection);
        check!(!isolate::Isolate::has_exception((*this).i_isolate), c"!i_isolate_->has_exception()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestVtable_2<T> {
    pub destroy: unsafe fn(*mut RegExpTestVtable<T>),
    pub delete: unsafe fn(*mut RegExpTestVtable<T>),
    pub set_up: unsafe fn(*mut RegExpTestVtable<T>),
    pub tear_down: unsafe fn(*mut RegExpTestVtable<T>),
    pub test_body: unsafe fn(*mut RegExpTestVtable<T>),
    pub setup: unsafe fn(*mut RegExpTestVtable<T>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub create_string: unsafe fn(*mut RegExpTestVtable<T>, ConstVector<T>) -> Handle<String>,
}

pub static REGEXP_TEST_U8_VTABLE: rt::Const<(
    rt::VTableOf<RegExpTestVtable_2<u8>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(RegExpTestVtable<u8>, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpTestVtable_2::<u8> {
            destroy: RegExpTestVtable::<u8>::destroy,
            delete: |p0| unsafe {
                RegExpTestVtable::<u8>::destroy(p0);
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
            create_string: |p0, p1| rt::pure_virtual(),
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(RegExpTestVtable<u8>, base_instantiation_type) as isize),
            -(offset_of!(RegExpTestVtable<u8>, base_instantiation_type) as isize),
            -(offset_of!(RegExpTestVtable<u8>, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(RegExpTestVtable<u8>, base_instantiation_type) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                RegExpTestVtable::<u8>::destroy(
                    (p0 as *mut u8).sub(offset_of!(RegExpTestVtable<u8>, base_instantiation_type))
                        as *mut RegExpTestVtable<u8>,
                )
            },
            delete: |p0| unsafe {
                RegExpTestVtable::<u8>::destroy(
                    (p0 as *mut u8).sub(offset_of!(RegExpTestVtable<u8>, base_instantiation_type))
                        as *mut RegExpTestVtable<u8>,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(RegExpTestVtable<u8>, base_instantiation_type)) as *mut rt::c_void
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::set_up(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::tear_down(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
        },
    },
));

static REGEXP_TEST_U8_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtableTestWithContext, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [120],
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
        offsets: [-120, -120, -120],
        offset_to_top: -120,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::destroy(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::destroy(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                );
                rt::operator_delete((p0 as *mut u8).sub(120) as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::set_up(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::tear_down(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
        },
    },
));
pub static REGEXP_TEST_U8_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const REGEXP_TEST_U8_VTABLE.0.0.slots as *const rt::Table,
    &raw const REGEXP_TEST_U8_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const REGEXP_TEST_U8_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const REGEXP_TEST_U8_VTABLE.0.1.slots as *const rt::Table,
]);

pub static REGEXP_TEST_U16_VTABLE: rt::Const<(
    rt::VTableOf<RegExpTestVtable_2<u16>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(RegExpTestVtable<u16>, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpTestVtable_2::<u16> {
            destroy: RegExpTestVtable::<u16>::destroy,
            delete: |p0| unsafe {
                RegExpTestVtable::<u16>::destroy(p0);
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
            create_string: |p0, p1| rt::pure_virtual(),
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(RegExpTestVtable<u16>, base_instantiation_type) as isize),
            -(offset_of!(RegExpTestVtable<u16>, base_instantiation_type) as isize),
            -(offset_of!(RegExpTestVtable<u16>, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(RegExpTestVtable<u16>, base_instantiation_type) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                RegExpTestVtable::<u16>::destroy(
                    (p0 as *mut u8).sub(offset_of!(RegExpTestVtable<u16>, base_instantiation_type))
                        as *mut RegExpTestVtable<u16>,
                )
            },
            delete: |p0| unsafe {
                RegExpTestVtable::<u16>::destroy(
                    (p0 as *mut u8).sub(offset_of!(RegExpTestVtable<u16>, base_instantiation_type))
                        as *mut RegExpTestVtable<u16>,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(RegExpTestVtable<u16>, base_instantiation_type)) as *mut rt::c_void
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::set_up(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::tear_down(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
        },
    },
));

static REGEXP_TEST_U16_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtableTestWithContext, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [120],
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
        offsets: [-120, -120, -120],
        offset_to_top: -120,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::destroy(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::destroy(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                );
                rt::operator_delete((p0 as *mut u8).sub(120) as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::set_up(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::tear_down(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
        },
    },
));
pub static REGEXP_TEST_U16_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const REGEXP_TEST_U16_VTABLE.0.0.slots as *const rt::Table,
    &raw const REGEXP_TEST_U16_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const REGEXP_TEST_U16_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const REGEXP_TEST_U16_VTABLE.0.1.slots as *const rt::Table,
]);

/// Domain over all combinations of regexp flags.
pub unsafe fn arbitrary_flags(ret: *mut Domain<FlagsPropertyHandlerFlags>) {
    // The unicode and unicode_sets bits are incompatible.
    rt::object!(
        BitFlagCombinationOfImpl,
        bits_supporting_unicode = bit_flag_combination_of(initializer_list::<i32> {
            __begin: &[
                flag::HAS_INDICES,
                flag::GLOBAL,
                flag::IGNORE_CASE,
                flag::MULTILINE,
                flag::STICKY,
                flag::UNICODE,
                flag::DOT_ALL
            ] as *const [Flag; 7] as *const Flag,
            __size: 7
        })
    );
    rt::object!(
        BitFlagCombinationOfImpl,
        bits_supporting_unicode_sets = bit_flag_combination_of(initializer_list::<i32> {
            __begin: &[
                flag::HAS_INDICES,
                flag::GLOBAL,
                flag::IGNORE_CASE,
                flag::MULTILINE,
                flag::STICKY,
                flag::UNICODE_SETS,
                flag::DOT_ALL
            ] as *const [Flag; 7] as *const Flag,
            __size: 7
        })
    );
    rt::local!(bits, OneOfImplFlag);
    {
        rt::temp!(t, BitFlagCombinationOfImpl);
        rt::temp!(t_2, BitFlagCombinationOfImpl);
        BitFlagCombinationOfImpl::construct_copy(t.p(), bits_supporting_unicode);
        one_of_2::<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl, Flag>(bits, t.live(), {
            BitFlagCombinationOfImpl::construct_copy(t_2.p(), bits_supporting_unicode_sets);
            t_2.live()
        });
    }
    let _bits = rt::guard(bits);
    rt::local!(flags, MapImplFlag);
    {
        rt::temp!(t, OneOfImplFlag);
        map::<ArbitraryFlagsClosure, OneOfImplFlag, FlagsPropertyHandlerFlags, VariantFlag, VectorFlags>(
            flags,
            ArbitraryFlagsClosure { _empty: 0 },
            {
                OneOfImplFlag::construct_copy_flag(t.p(), bits);
                t.live()
            },
        );
    }
    let _flags = rt::guard(flags);
    // Filter out any other incompatibilities.
    *ret = {
        rt::temp!(t, MapImplFlag);
        rt::temp!(t_2, FilterImpl<FlagsPropertyHandlerFlags>);
        filter::<FlagsPropertyHandlerFlags, ArbitraryFlagsClosure_2, MapImplFlag, tuple<VariantFlag>>(
            t_2.p(),
            ArbitraryFlagsClosure_2 { _empty: 0 },
            {
                MapImplFlag::construct_copy(t.p(), flags);
                t.live()
            },
        );
        Domain::<FlagsPropertyHandlerFlags>::new::<DomainBaseFlags, FilterImpl<FlagsPropertyHandlerFlags>>(
            t_2.live() as *mut DomainBaseFlags
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryFlagsClosure {
    pub _empty: u8,
}

impl ArbitraryFlagsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, bits: Flag) -> FlagsPropertyHandlerFlags {
        FlagsPropertyHandlerFlags::from_flag(bits)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryFlagsClosure_2 {
    pub _empty: u8,
}

impl ArbitraryFlagsClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, f: FlagsPropertyHandlerFlags) -> bool { RegExp::verify_flags(f) }
}

pub trait Call_2<T, U>: Sized {
    unsafe fn call(this: *const Self, bits: T) -> U;
}

impl Call_2<Flag, FlagsPropertyHandlerFlags> for ArbitraryFlagsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, bits: Flag) -> FlagsPropertyHandlerFlags {
        ArbitraryFlagsClosure::call(this, bits)
    }
}

impl minimize_command::Call<FlagsPropertyHandlerFlags, bool, 0, (), 0> for ArbitraryFlagsClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, f: FlagsPropertyHandlerFlags) -> bool { ArbitraryFlagsClosure_2::call(this, f) }
}

/// Domain over bytes for a test string to test regular expressions on.
/// The resulting strings will consist of a fixed example, simple strings
/// of just a, b and space, strings with printable ascii characters and
/// strings with arbitrary characters.
pub unsafe fn arbitrary_bytes<T: Copy, U: Copy, V: Copy>(
    ret: *mut Domain<vector<T, allocator<T>>>,
    example: *const vector<T, allocator<T>>,
) where
    VectorConstructTransaction<
        vector<T, allocator<T>>,
        allocator<vector<T, allocator<T>>>,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
    >: rt::Destroy,
    DomainModel<ElementOfImpl<vector<T, allocator<T>>>, vector<T, allocator<T>>>:
        rt::Destroy + Construct<ElementOfImpl<vector<T, allocator<T>>>>,
    vector<T, allocator<T>>:
        rt::Destroy + ConstructCopy<*const vector<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    DomainModel<
        MapImpl<ArbitraryBytesClosure<T>, OneOfImplI8, T, VariantElementOfImplCorpusTypeI8, vector<T, allocator<T>>>,
        T,
    >: rt::Destroy
        + Construct<
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                VariantElementOfImplCorpusTypeI8,
                vector<T, allocator<T>>,
            >,
        >,
    MapImpl<ArbitraryBytesClosure<T>, OneOfImplI8, T, VariantElementOfImplCorpusTypeI8, vector<T, allocator<T>>>:
        rt::Destroy,
    DomainModel<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                VariantElementOfImplCorpusTypeI8,
                vector<T, allocator<T>>,
            >,
            ListI8VariantTupleAllocator,
        >,
        vector<T, allocator<T>>,
    >: rt::Destroy
        + Construct<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    VariantElementOfImplCorpusTypeI8,
                    vector<T, allocator<T>>,
                >,
                ListI8VariantTupleAllocator,
            >,
        >,
    DomainModel<MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>, T>:
        rt::Destroy + Construct<MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>>,
    MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>: rt::Destroy,
    DomainModel<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
            ListI8TupleAllocator,
        >,
        vector<T, allocator<T>>,
    >: rt::Destroy
        + Construct<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
                ListI8TupleAllocator,
            >,
        >,
    ArbitraryImpl<T>: rt::Destroy + New,
    DomainModel<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            ArbitraryImpl<T>,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional_2<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >,
        vector<T, allocator<T>>,
    >: rt::Destroy
        + Construct<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
        >,
    VectorConstructTransaction<
        DictionaryEntry<vector<T, allocator<T>>>,
        allocator<DictionaryEntry<vector<T, allocator<T>>>>,
        vector<DictionaryEntry<vector<T, allocator<T>>>, allocator<DictionaryEntry<vector<T, allocator<T>>>>>,
    >: rt::Destroy,
    ElementOfImpl<vector<T, allocator<T>>>: rt::Destroy,
    SequenceContainerOfImpl<
        vector<T, allocator<T>>,
        MapImpl<ArbitraryBytesClosure<T>, OneOfImplI8, T, VariantElementOfImplCorpusTypeI8, vector<T, allocator<T>>>,
        ListI8VariantTupleAllocator,
    >: rt::Destroy,
    SequenceContainerOfImpl<
        vector<T, allocator<T>>,
        MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
        ListI8TupleAllocator,
    >: rt::Destroy,
    SequenceContainerOfImpl<
        vector<T, allocator<T>>,
        ArbitraryImpl<T>,
        vector<T, allocator<T>>,
        ContainerDictionary<vector<T, allocator<T>>>,
        optional_2<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >,
    >: rt::Destroy,
    unique_ptr<DomainModel<U, vector<T, allocator<T>>>, default_delete<DomainModel<U, vector<T, allocator<T>>>>>:
        rt::Destroy,
    U: rt::Destroy + one_of_impl::Construct<T>,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::New + NewCopy + NewMove,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>:
        functional::New + NewMove + NewCopy,
    DomainModel<U, vector<T, allocator<T>>>: Construct_2<U>,
{
    let signed_to_unsigned = ArbitraryBytesClosure::<T> { _empty: 0, _of: std::marker::PhantomData };
    rt::local!(just_example, ElementOfImpl<vector<T, allocator<T>>>);
    {
        rt::temp!(t, vector<T, allocator<T>>);
        <vector<T, allocator<T>> as ConstructCopy<
            *const vector<T, allocator<T>>,
            0,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            0,
        >>::construct_copy(t.p(), example);
        just_vector::<T>(just_example, t.live());
    }
    let _just_example = rt::guard(just_example);
    rt::local!(
        simple_char,
        MapImpl<ArbitraryBytesClosure<T>, OneOfImplI8, T, VariantElementOfImplCorpusTypeI8, vector<T, allocator<T>>>
    );
    {
        rt::temp!(t, InRangeImpl<i8>);
        rt::temp!(t_3, ElementOfImpl<i8>);
        rt::temp!(t_2, OneOfImplI8);
        one_of_i8(
            t_2.p(),
            {
                in_range::<i8>(t.p(), b'a' as i8, b'b' as i8);
                t.live()
            },
            {
                just_2::<i8>(t_3.p(), b' ' as i8);
                t_3.live()
            },
        );
        map::<ArbitraryBytesClosure<T>, OneOfImplI8, T, VariantElementOfImplCorpusTypeI8, vector<T, allocator<T>>>(
            simple_char,
            signed_to_unsigned,
            t_2.live(),
        );
    }
    let _simple_char = rt::guard(simple_char);
    rt::local!(
        simple_chars,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                VariantElementOfImplCorpusTypeI8,
                vector<T, allocator<T>>,
            >,
            ListI8VariantTupleAllocator,
        >
    );
    {
        rt::temp!(
            t,
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                VariantElementOfImplCorpusTypeI8,
                vector<T, allocator<T>>,
            >
        );
        rt::temp!(
            t_2,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    VariantElementOfImplCorpusTypeI8,
                    vector<T, allocator<T>>,
                >,
                ListI8VariantTupleAllocator,
            >
        );
        container_of::<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    VariantElementOfImplCorpusTypeI8,
                    vector<T, allocator<T>>,
                >,
                ListI8VariantTupleAllocator,
            >,
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                VariantElementOfImplCorpusTypeI8,
                vector<T, allocator<T>>,
            >,
        >(t_2.p(), {
            MapImpl::<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                VariantElementOfImplCorpusTypeI8,
                vector<T, allocator<T>>,
            >::construct_copy(t.p(), simple_char);
            t.live()
        });
        <SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                VariantElementOfImplCorpusTypeI8,
                vector<T, allocator<T>>,
            >,
            ListI8VariantTupleAllocator,
        >>::construct_copy(
            simple_chars,
            <ContainerOfImplBase<
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        VariantElementOfImplCorpusTypeI8,
                        vector<T, allocator<T>>,
                    >,
                    ListI8VariantTupleAllocator,
                >,
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    VariantElementOfImplCorpusTypeI8,
                    vector<T, allocator<T>>,
                >,
                ListI8VariantTupleAllocator,
            >>::with_max_size(
                t_2.live()
                    as *mut ContainerOfImplBase<
                        SequenceContainerOfImpl<
                            vector<T, allocator<T>>,
                            MapImpl<
                                ArbitraryBytesClosure<T>,
                                OneOfImplI8,
                                T,
                                VariantElementOfImplCorpusTypeI8,
                                vector<T, allocator<T>>,
                            >,
                            ListI8VariantTupleAllocator,
                        >,
                        vector<T, allocator<T>>,
                        MapImpl<
                            ArbitraryBytesClosure<T>,
                            OneOfImplI8,
                            T,
                            VariantElementOfImplCorpusTypeI8,
                            vector<T, allocator<T>>,
                        >,
                        ListI8VariantTupleAllocator,
                    >,
                10,
            ),
        );
    }
    let _simple_chars = rt::guard(simple_chars);
    rt::local!(printable_char, MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>);
    {
        rt::temp!(t, InRangeImpl<i8>);
        printable_ascii_char(t.p());
        map::<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>(
            printable_char,
            signed_to_unsigned,
            t.live(),
        );
    }
    let _printable_char = rt::guard(printable_char);
    rt::local!(
        printable_chars,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
            ListI8TupleAllocator,
        >
    );
    {
        rt::temp!(t, MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>);
        rt::temp!(
            t_2,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
                ListI8TupleAllocator,
            >
        );
        container_of::<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
                ListI8TupleAllocator,
            >,
            MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
        >(t_2.p(), {
            MapImpl::<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>::construct_copy(
                t.p(),
                printable_char,
            );
            t.live()
        });
        <SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
            ListI8TupleAllocator,
        >>::construct_copy(
            printable_chars,
            <ContainerOfImplBase<
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
                    ListI8TupleAllocator,
                >,
                vector<T, allocator<T>>,
                MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
                ListI8TupleAllocator,
            >>::with_max_size(
                t_2.live()
                    as *mut ContainerOfImplBase<
                        SequenceContainerOfImpl<
                            vector<T, allocator<T>>,
                            MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
                            ListI8TupleAllocator,
                        >,
                        vector<T, allocator<T>>,
                        MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
                        ListI8TupleAllocator,
                    >,
                10,
            ),
        );
    }
    let _printable_chars = rt::guard(printable_chars);
    rt::local!(
        arbitrary_chars,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            ArbitraryImpl<T>,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional_2<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >
    );
    {
        rt::temp!(t, ArbitraryImpl<T>);
        rt::temp!(
            t_2,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >
        );
        container_of_vector::<
            T,
            ArbitraryImpl<T>,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional_2<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >(t_2.p(), {
            arbitrary::<T>(t.p());
            t.live()
        });
        SequenceContainerOfImpl::<
            vector<T, allocator<T>>,
            ArbitraryImpl<T>,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional_2<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >::construct_copy(
            arbitrary_chars,
            ContainerOfImplBase::<
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >::with_max_size(
                t_2.live()
                    as *mut ContainerOfImplBase<
                        SequenceContainerOfImpl<
                            vector<T, allocator<T>>,
                            ArbitraryImpl<T>,
                            vector<T, allocator<T>>,
                            ContainerDictionary<vector<T, allocator<T>>>,
                            optional_2<
                                DictionaryEntry<vector<T, allocator<T>>>,
                                __optional_move_base<
                                    DictionaryEntry<vector<T, allocator<T>>>,
                                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                                >,
                            >,
                        >,
                        vector<T, allocator<T>>,
                        ArbitraryImpl<T>,
                        vector<T, allocator<T>>,
                        ContainerDictionary<vector<T, allocator<T>>>,
                        optional_2<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_move_base<
                                DictionaryEntry<vector<T, allocator<T>>>,
                                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                            >,
                        >,
                    >,
                10,
            ),
        );
    }
    let _arbitrary_chars = rt::guard(arbitrary_chars);
    *ret = {
        rt::temp!(t, ElementOfImpl<vector<T, allocator<T>>>);
        rt::temp!(
            t_2,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    VariantElementOfImplCorpusTypeI8,
                    vector<T, allocator<T>>,
                >,
                ListI8VariantTupleAllocator,
            >
        );
        rt::temp!(
            t_3,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
                ListI8TupleAllocator,
            >
        );
        rt::temp!(
            t_4,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >
        );
        rt::temp!(t_5, U);
        one_of_vector_sequence_container_of_impl::<U, T>(
            t_5.p(),
            {
                <ElementOfImpl<vector<T, allocator<T>>>>::construct_copy(t.p(), just_example);
                t.live()
            },
            {
                <SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        VariantElementOfImplCorpusTypeI8,
                        vector<T, allocator<T>>,
                    >,
                    ListI8VariantTupleAllocator,
                >>::construct_copy(t_2.p(), simple_chars);
                t_2.live()
            },
            {
                <SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
                    ListI8TupleAllocator,
                >>::construct_copy(t_3.p(), printable_chars);
                t_3.live()
            },
            {
                SequenceContainerOfImpl::<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >::construct_copy(t_4.p(), arbitrary_chars);
                t_4.live()
            },
        );
        Domain::<vector<T, allocator<T>>>::new::<V, U>(t_5.live() as *mut V)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryBytesClosure<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl ArbitraryBytesClosure<u8> {
    #[inline]
    pub unsafe fn call(this: *const Self, cr: i8) -> u8 { cr as u8 }
}

impl ArbitraryBytesClosure<u16> {
    #[inline]
    pub unsafe fn call(this: *const Self, cr: i8) -> u16 { cr as u16 }
}

pub trait Call<T, U>: Sized {
    unsafe fn call(this: *const Self, cr: T) -> U;
}

impl Call<i8, u8> for ArbitraryBytesClosure<u8> {
    #[inline(always)]
    unsafe fn call(this: *const Self, cr: i8) -> u8 { ArbitraryBytesClosure::<u8>::call(this, cr) }
}

impl Call<i8, u16> for ArbitraryBytesClosure<u16> {
    #[inline(always)]
    unsafe fn call(this: *const Self, cr: i8) -> u16 { ArbitraryBytesClosure::<u16>::call(this, cr) }
}

pub unsafe fn arbitrary_one_bytes(ret: *mut Domain<VectorWasmType>) {
    {
        let mut t = rt::room!([u8; 6]);
        rt::temp!(t_2, VectorWasmType);
        VectorWasmType::construct_from_initializer_list_initializer_list_2(
            t_2.p(),
            initializer_list::<u8> {
                __begin: {
                    t = [b'f', b'o', b'o', b'b', b'a', b'r'];
                    &raw const t
                } as *const u8,
                __size: 6,
            },
        );
        arbitrary_bytes::<u8, OneOfImplU8, DomainBaseU8VectorElementOfImplOneOfImpl>(ret, t_2.live());
    }
}

pub unsafe fn arbitrary_two_bytes(ret: *mut Domain<VectorU16Allocator>) {
    {
        let mut t = rt::room!([u16; 6]);
        rt::temp!(t_2, VectorU16Allocator);
        VectorU16Allocator::construct_from_initializer_list(
            t_2.p(),
            initializer_list::<u16> {
                __begin: {
                    t = [b'f' as u16, 0xD83D, 0xDCA9, b'b' as u16, b'a' as u16, 0x2603];
                    &raw const t
                } as *const u16,
                __size: 6,
            },
        );
        arbitrary_bytes::<u16, OneOfImplU16, DomainBaseU16VectorElementOfImplOneOfImpl>(ret, t_2.live());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpOneByteTest {
    pub base_fixture: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
    pub context: Local<Context>,
    pub isolate: *mut Isolate,
    pub i_isolate: *mut isolate::Isolate,
    pub factory: *mut Factory,
    pub base_instantiation_type: PerFuzzTestFixture,
}

impl RegExpOneByteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *((this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture) =
            PerFuzzTestFixture::new();
        Self::construct_base(this, REGEXP_ONE_BYTE_TEST_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
        RegExpTestVtable::<u8>::construct_base(this as *mut RegExpTestVtable<u8>, vtt.add(1));
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, REGEXP_ONE_BYTE_TEST_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::destroy(
            (this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        RegExpTestVtable::<u8>::destroy_base(this as *mut RegExpTestVtable<u8>, vtt.add(1));
    }
}

impl modules_fuzztest::Construct for RegExpOneByteTest {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { RegExpOneByteTest::construct(this) }
}

impl RegExpOneByteTest {
    #[inline]
    pub unsafe fn create_string(this: *mut Self, test_input: ConstVector<u8>) -> Handle<String> {
        FactoryBase::<Factory>::new_string_from_one_byte(
            (*this).factory as *mut FactoryBase<Factory>,
            test_input,
            AllocationType::Young,
        )
        .to_handle_checked()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpOneByteTestVtable {
    pub destroy: unsafe fn(*mut RegExpOneByteTest),
    pub delete: unsafe fn(*mut RegExpOneByteTest),
    pub set_up: unsafe fn(*mut RegExpOneByteTest),
    pub tear_down: unsafe fn(*mut RegExpOneByteTest),
    pub test_body: unsafe fn(*mut RegExpOneByteTest),
    pub setup: unsafe fn(*mut RegExpOneByteTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub create_string: unsafe fn(*mut RegExpOneByteTest, ConstVector<u8>) -> Handle<String>,
}

pub static REGEXP_ONE_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTableOf<RegExpOneByteTestVtable, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(RegExpOneByteTest, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpOneByteTestVtable {
            destroy: RegExpOneByteTest::destroy,
            delete: |p0| unsafe {
                RegExpOneByteTest::destroy(p0);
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
            create_string: RegExpOneByteTest::create_string,
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(RegExpOneByteTest, base_instantiation_type) as isize),
            -(offset_of!(RegExpOneByteTest, base_instantiation_type) as isize),
            -(offset_of!(RegExpOneByteTest, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(RegExpOneByteTest, base_instantiation_type) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                RegExpOneByteTest::destroy((p0 as *mut u8).sub(offset_of!(RegExpOneByteTest, base_instantiation_type))
                    as *mut RegExpOneByteTest)
            },
            delete: |p0| unsafe {
                RegExpOneByteTest::destroy((p0 as *mut u8).sub(offset_of!(RegExpOneByteTest, base_instantiation_type))
                    as *mut RegExpOneByteTest);
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(RegExpOneByteTest, base_instantiation_type)) as *mut rt::c_void
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::set_up(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::tear_down(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
        },
    },
));

static REGEXP_ONE_BYTE_TEST_VTT_TABLES: rt::Const<(
    rt::VTableOf<RegExpTestVtable_2<u8>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
    rt::VTableOf<GoogleTestFixtureAdapterVtableTestWithContext, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [120],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpTestVtable_2::<u8> {
            destroy: RegExpTestVtable::<u8>::destroy,
            delete: |p0| unsafe {
                RegExpTestVtable::<u8>::destroy(p0);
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
            create_string: |p0, p1| rt::pure_virtual(),
        },
    },
    rt::VTableOf {
        offsets: [-120, -120, -120],
        offset_to_top: -120,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                RegExpTestVtable::<u8>::destroy(
                    (p0 as *mut u8).sub(offset_of!(RegExpTestVtable<u8>, base_instantiation_type))
                        as *mut RegExpTestVtable<u8>,
                )
            },
            delete: |p0| unsafe {
                RegExpTestVtable::<u8>::destroy(
                    (p0 as *mut u8).sub(offset_of!(RegExpTestVtable<u8>, base_instantiation_type))
                        as *mut RegExpTestVtable<u8>,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(RegExpTestVtable<u8>, base_instantiation_type)) as *mut rt::c_void
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::set_up(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::tear_down(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
        },
    },
    rt::VTableOf {
        offsets: [120],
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
        offsets: [-120, -120, -120],
        offset_to_top: -120,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::destroy(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::destroy(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                );
                rt::operator_delete((p0 as *mut u8).sub(120) as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::set_up(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::tear_down(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
        },
    },
));
pub static REGEXP_ONE_BYTE_TEST_VTT: rt::Const<[*const rt::Table; 6]> = rt::Const::new([
    &raw const REGEXP_ONE_BYTE_TEST_VTABLE.0.0.slots as *const rt::Table,
    &raw const REGEXP_ONE_BYTE_TEST_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const REGEXP_ONE_BYTE_TEST_VTT_TABLES.0.2.slots as *const rt::Table,
    &raw const REGEXP_ONE_BYTE_TEST_VTT_TABLES.0.3.slots as *const rt::Table,
    &raw const REGEXP_ONE_BYTE_TEST_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const REGEXP_ONE_BYTE_TEST_VTABLE.0.1.slots as *const rt::Table,
]);

pub static FUZZTEST_REG_REGEXP_ONE_BYTE_TEST_RUN_REGEXP: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_regexp_one_byte_test_run_regexp() {
    _ = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_2, RegistrationStringDefaultRegistrationBaseRegExpOneByteTest);
        rt::temp!(t_5, InGrammarImpl);
        rt::temp!(t_6, Domain<FlagsPropertyHandlerFlags>);
        rt::temp!(t_7, Domain<VectorWasmType>);
        rt::temp!(t_8, RegistrationStringRegistrationWithDomainsBaseRegExpOneByteTest);
        *RegistrationToken::assign::<
            RegExpOneByteTest,
            RegistrationWithDomainsBaseI8CharTraitsU8,
            InGrammarImpl,
            Domain<FlagsPropertyHandlerFlags>,
            Domain<VectorWasmType>,
            ASTNode,
            CopyableAny,
            CopyableAny,
        >(&mut RegistrationToken { _empty: 0 }, {
            RegistrationStringDefaultRegistrationBaseRegExpOneByteTest::with_domains_move_domain::<
                InGrammarImpl,
                ASTNode,
                unsafe fn(*mut TupleFlagsFlagsU8, *mut TypedDomainConceptVtable<TupleFlagsFlagsU8>, BitGenRef),
                unsafe fn(
                    *mut TupleFlagsFlagsU8,
                    *const TypedDomainConceptVtable<TupleFlagsFlagsU8>,
                    *const CopyableAny,
                ),
            >(
                t_8.p(),
                {
                    get_registration_with_fixture::<RegExpOneByteTest, DefaultRegistrationBaseI8CharTraitsU8>(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"RegExpOneByteTest".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"RunRegExp".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/regexp/regexp-fuzzer.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        162,
                        rt::MemberFn::new(
                            RegExpTestVtable::<u8>::run_regexp
                                as unsafe fn(
                                    *mut RegExpTestVtable<u8>,
                                    *const basic_string<i8>,
                                    *const FlagsPropertyHandlerFlags,
                                    *const VectorWasmType,
                                ),
                        ),
                    );
                    t_2.live()
                },
                {
                    in_pattern_grammar(t_5.p());
                    t_5.live()
                },
                {
                    arbitrary_flags(t_6.p());
                    t_6.live()
                },
                {
                    arbitrary_one_bytes(t_7.p());
                    t_7.live()
                },
            );
            t_8.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTwoByteTest {
    pub base_fixture: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
    pub context: Local<Context>,
    pub isolate: *mut Isolate,
    pub i_isolate: *mut isolate::Isolate,
    pub factory: *mut Factory,
    pub base_instantiation_type: PerFuzzTestFixture,
}

impl RegExpTwoByteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *((this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture) =
            PerFuzzTestFixture::new();
        Self::construct_base(this, REGEXP_TWO_BYTE_TEST_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
        RegExpTestVtable::<u16>::construct_base(this as *mut RegExpTestVtable<u16>, vtt.add(1));
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, REGEXP_TWO_BYTE_TEST_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::destroy(
            (this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        RegExpTestVtable::<u16>::destroy_base(this as *mut RegExpTestVtable<u16>, vtt.add(1));
    }
}

impl modules_fuzztest::Construct for RegExpTwoByteTest {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { RegExpTwoByteTest::construct(this) }
}

impl RegExpTwoByteTest {
    #[inline]
    pub unsafe fn create_string(this: *mut Self, test_input: ConstVector<u16>) -> Handle<String> {
        Factory::new_string_from_two_byte((*this).factory, test_input, AllocationType::Young).to_handle_checked()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTwoByteTestVtable {
    pub destroy: unsafe fn(*mut RegExpTwoByteTest),
    pub delete: unsafe fn(*mut RegExpTwoByteTest),
    pub set_up: unsafe fn(*mut RegExpTwoByteTest),
    pub tear_down: unsafe fn(*mut RegExpTwoByteTest),
    pub test_body: unsafe fn(*mut RegExpTwoByteTest),
    pub setup: unsafe fn(*mut RegExpTwoByteTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub create_string: unsafe fn(*mut RegExpTwoByteTest, ConstVector<u16>) -> Handle<String>,
}

pub static REGEXP_TWO_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTableOf<RegExpTwoByteTestVtable, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(RegExpTwoByteTest, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpTwoByteTestVtable {
            destroy: RegExpTwoByteTest::destroy,
            delete: |p0| unsafe {
                RegExpTwoByteTest::destroy(p0);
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
            create_string: RegExpTwoByteTest::create_string,
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(RegExpTwoByteTest, base_instantiation_type) as isize),
            -(offset_of!(RegExpTwoByteTest, base_instantiation_type) as isize),
            -(offset_of!(RegExpTwoByteTest, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(RegExpTwoByteTest, base_instantiation_type) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                RegExpTwoByteTest::destroy((p0 as *mut u8).sub(offset_of!(RegExpTwoByteTest, base_instantiation_type))
                    as *mut RegExpTwoByteTest)
            },
            delete: |p0| unsafe {
                RegExpTwoByteTest::destroy((p0 as *mut u8).sub(offset_of!(RegExpTwoByteTest, base_instantiation_type))
                    as *mut RegExpTwoByteTest);
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(RegExpTwoByteTest, base_instantiation_type)) as *mut rt::c_void
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::set_up(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::tear_down(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
        },
    },
));

static REGEXP_TWO_BYTE_TEST_VTT_TABLES: rt::Const<(
    rt::VTableOf<RegExpTestVtable_2<u16>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
    rt::VTableOf<GoogleTestFixtureAdapterVtableTestWithContext, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [120],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpTestVtable_2::<u16> {
            destroy: RegExpTestVtable::<u16>::destroy,
            delete: |p0| unsafe {
                RegExpTestVtable::<u16>::destroy(p0);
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
            create_string: |p0, p1| rt::pure_virtual(),
        },
    },
    rt::VTableOf {
        offsets: [-120, -120, -120],
        offset_to_top: -120,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                RegExpTestVtable::<u16>::destroy(
                    (p0 as *mut u8).sub(offset_of!(RegExpTestVtable<u16>, base_instantiation_type))
                        as *mut RegExpTestVtable<u16>,
                )
            },
            delete: |p0| unsafe {
                RegExpTestVtable::<u16>::destroy(
                    (p0 as *mut u8).sub(offset_of!(RegExpTestVtable<u16>, base_instantiation_type))
                        as *mut RegExpTestVtable<u16>,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(RegExpTestVtable<u16>, base_instantiation_type)) as *mut rt::c_void
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::set_up(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::tear_down(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
        },
    },
    rt::VTableOf {
        offsets: [120],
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
        offsets: [-120, -120, -120],
        offset_to_top: -120,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::destroy(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::destroy(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                );
                rt::operator_delete((p0 as *mut u8).sub(120) as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::set_up(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::tear_down(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
        },
    },
));
pub static REGEXP_TWO_BYTE_TEST_VTT: rt::Const<[*const rt::Table; 6]> = rt::Const::new([
    &raw const REGEXP_TWO_BYTE_TEST_VTABLE.0.0.slots as *const rt::Table,
    &raw const REGEXP_TWO_BYTE_TEST_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const REGEXP_TWO_BYTE_TEST_VTT_TABLES.0.2.slots as *const rt::Table,
    &raw const REGEXP_TWO_BYTE_TEST_VTT_TABLES.0.3.slots as *const rt::Table,
    &raw const REGEXP_TWO_BYTE_TEST_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const REGEXP_TWO_BYTE_TEST_VTABLE.0.1.slots as *const rt::Table,
]);

pub static FUZZTEST_REG_REGEXP_TWO_BYTE_TEST_RUN_REGEXP: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_regexp_two_byte_test_run_regexp() {
    _ = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_2, RegistrationStringDefaultRegistrationBaseRegExpTwoByteTest);
        rt::temp!(t_5, InGrammarImpl);
        rt::temp!(t_6, Domain<FlagsPropertyHandlerFlags>);
        rt::temp!(t_7, Domain<VectorU16Allocator>);
        rt::temp!(t_8, RegistrationStringRegistrationWithDomainsBaseRegExpTwoByteTest);
        *RegistrationToken::assign::<
            RegExpTwoByteTest,
            RegistrationWithDomainsBaseI8CharTraitsU16,
            InGrammarImpl,
            Domain<FlagsPropertyHandlerFlags>,
            Domain<VectorU16Allocator>,
            ASTNode,
            CopyableAny,
            CopyableAny,
        >(&mut RegistrationToken { _empty: 0 }, {
            RegistrationStringDefaultRegistrationBaseRegExpTwoByteTest::with_domains_move_domain::<
                InGrammarImpl,
                ASTNode,
                unsafe fn(*mut TupleFlagsFlagsU16, *mut TypedDomainConceptVtable<TupleFlagsFlagsU16>, BitGenRef),
                unsafe fn(
                    *mut TupleFlagsFlagsU16,
                    *const TypedDomainConceptVtable<TupleFlagsFlagsU16>,
                    *const CopyableAny,
                ),
            >(
                t_8.p(),
                {
                    get_registration_with_fixture::<RegExpTwoByteTest, DefaultRegistrationBaseI8CharTraitsU16>(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"RegExpTwoByteTest".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"RunRegExp".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/regexp/regexp-fuzzer.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        174,
                        rt::MemberFn::new(
                            RegExpTestVtable::<u16>::run_regexp
                                as unsafe fn(
                                    *mut RegExpTestVtable<u16>,
                                    *const basic_string<i8>,
                                    *const FlagsPropertyHandlerFlags,
                                    *const VectorU16Allocator,
                                ),
                        ),
                    );
                    t_2.live()
                },
                {
                    in_pattern_grammar(t_5.p());
                    t_5.live()
                },
                {
                    arbitrary_flags(t_6.p());
                    t_6.live()
                },
                {
                    arbitrary_two_bytes(t_7.p());
                    t_7.live()
                },
            );
            t_8.live()
        })
    };
}
