// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regexp/regexp-fuzzer.cc

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{GarbageCollectionType, Isolate};
use crate::include::v8_local_handle::Local;
use crate::lib::{functional, memory};
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::functional::{NewCopy, NewMove, __policy_func, __policy_storage};
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::list;
use crate::lib::memory::{ConstructAtChunkSourceChunk, allocator, default_delete, unique_ptr};
use crate::lib::optional::{
    __optional_destruct_base, __optional_move_assign_base, __optional_move_base, optional, optional_2,
};
use crate::lib::string::string;
use crate::lib::tuple::{
    TupleFlagVariant, TupleI8Variant, TupleInRangeImpl, TupleOneOfImpl, TupleStringBasicStringFlagsU16,
    TupleStringBasicStringFlagsU8,
};
use crate::lib::variant::{UnionAvailable, __copy_constructor, __traits, __union_1, variant};
use crate::lib::vector::{VectorConstructTransaction, vector};
use crate::src::base::flags::Flags;
use crate::src::base::logging::check;
use crate::src::base::macros::{Use, use_};
use crate::src::base::vector::Vector;
use crate::src::common::globals::AllocationType;
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::string::String;
use crate::src::regexp::regexp::RegExp;
use crate::src::regexp::regexp_flags::{Flag, flag};
use crate::test_::unittests::copies::lib::tuple::TupleI8;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplFlag, OneOfImplI8,
};
use crate::test_::unittests::regexp::regexp_grammar::in_pattern_grammar;
use crate::test_::unittests::test_utils::TestWithContext;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    arbitrary, bit_flag_combination_of, container_of, container_of_vector, filter, in_range, just, just_vector, map,
    one_of, one_of_flag, one_of_i8, printable_ascii_char,
};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter, GoogleTestFixtureAdapterVtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::SequenceContainerOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{Construct, New};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{DomainModel, TypedDomainConcept};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{Call, MapImpl, MapImplFlag};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::OneOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixtureVtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBaseI8U16, DefaultRegistrationBaseI8U8, Registration, RegistrationDefaultRegistrationBase,
    RegistrationWithDomainsBase, get_registration_with_fixture,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestSetupShouldBeSpelledSetUp};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest<T> {
    pub base_fixture: TestWithContext,
    pub context: Local<Context>,
    pub isolate: Ptr<Isolate>,
    pub i_isolate: Ptr<isolate::Isolate>,
    pub factory: Ptr<Factory>,
    pub base_instantiation_type: PerFuzzTestFixture,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] RegExpTest<T>, base_fixture: TestWithContext);

impl<T: Copy> RegExpTest<T> {
    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.p().cast::<GoogleTestFixtureAdapter<TestWithContext>>().construct_base(vtt.add(1));
        *self.p().cast::<Ptr<rt::Table>>().m() = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.m().context = self.context();
        self.m().isolate = self.isolate();
        self.m().i_isolate = self.isolate.cast();
        self.m().factory = self.i_isolate.factory();
        V8_FLAGS.expose_gc.set(true);
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.p().cast::<GoogleTestFixtureAdapter<TestWithContext>>().destroy_base(vtt.add(1));
    }

    pub unsafe fn test(&self, regexp: DirectHandle<JSRegExp>, subject: DirectHandle<String>) {
        rt::object!(try_catch = TryCatch::construct(self.isolate));
        // Exceptions will be swallowed by the try/catch above.
        use_!(Use::new(Ptr::to(&mut RegExp::exec_single(
            self.i_isolate,
            regexp,
            subject,
            0,
            RegExpMatchInfo::make(self.i_isolate, 2, AllocationType::Young)
        ))));
    }

    pub unsafe fn run_regexp<U: Copy>(
        &self,
        regexp_input: Ptr<string>,
        flags: Ptr<Flags<i32, i32, i32>>,
        test_input: Ptr<vector<T, allocator<T>>>,
    ) where
        U: CreateString<T>,
    {
        check!(!self.i_isolate.has_exception(), c"!i_isolate_->has_exception()");
        if regexp_input.size() > 2147483647 {
            return;
        }
        // Convert input string.
        let maybe_source = MaybeDirectHandle::from_maybe_handle(
            self.factory.new_string_from_utf8(regexp_input.to_basic_string_view(), AllocationType::Young),
        );
        let mut source = <DirectHandle<String>>::new();
        if !maybe_source.to_handle(source.p()) {
            self.i_isolate.clear_exception();
            return;
        }
        // Create regexp.
        let mut regexp = <DirectHandle<JSRegExp>>::new();
        {
            check!(!self.i_isolate.has_exception(), c"!i_isolate_->has_exception()");
            rt::object!(try_catch_inner = TryCatch::construct(self.isolate));
            let maybe_regexp = JSRegExp::make(
                self.i_isolate,
                source,
                JSRegExp::as_js_regexp_flags(*flags),
                /* backtrack_limit */ 1000000,
            );
            if !maybe_regexp.to_handle(regexp.p()) {
                self.i_isolate.clear_exception();
                return;
            }
        }
        // Convert input bytes for the subject string.
        let subject = self.p().cast::<U>().create_string(Vector::with_data(test_input.data(), test_input.size()));
        // Test the regexp on the subject, itself and an empty string.
        self.test(regexp, DirectHandle::from_handle(subject));
        self.test(regexp, source);
        self.test(regexp, DirectHandle::from_handle_internalized_string(self.factory.empty_string()));
        self.isolate.request_garbage_collection_for_testing(GarbageCollectionType::FullGarbageCollection);
        check!(!self.i_isolate.has_exception(), c"!i_isolate_->has_exception()");
    }
}

impl RegExpTest<u8> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(REGEXP_TEST_U8_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().destroy();
    }

    pub unsafe fn run_regexp_plain(
        p0: *mut Self,
        p1: *const string,
        p2: *const Flags<i32, i32, i32>,
        p3: *const vector<u8, allocator<u8>>,
    ) {
        (*p0).run_regexp::<RegExpOneByteTest>(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3))
    }
}

impl RegExpTest<u16> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(REGEXP_TEST_U16_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().destroy();
    }

    pub unsafe fn run_regexp_plain(
        p0: *mut Self,
        p1: *const string,
        p2: *const Flags<i32, i32, i32>,
        p3: *const vector<u16, allocator<u16>>,
    ) {
        (*p0).run_regexp::<RegExpTwoByteTest>(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestVtable<T> {
    pub destroy: unsafe fn(*mut RegExpTest<T>),
    pub delete: unsafe fn(*mut RegExpTest<T>),
    pub set_up: unsafe fn(*mut RegExpTest<T>),
    pub tear_down: unsafe fn(*mut RegExpTest<T>),
    pub test_body: unsafe fn(*mut RegExpTest<T>),
    pub setup: unsafe fn(*mut RegExpTest<T>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub create_string: unsafe fn(*mut RegExpTest<T>, Vector<T>) -> Handle_2<String>,
}

pub static REGEXP_TEST_U8_VTABLE: rt::Const<(
    rt::VTableOf<RegExpTestVtable<u8>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(RegExpTest<u8>, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RegExpTestVtable::<u8> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithContext>).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithContext>).tear_down() },
            test_body: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithContext>).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            create_string: |p0, p1| rt::pure_virtual(),
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(RegExpTest<u8>, base_instantiation_type) as isize),
            -(offset_of!(RegExpTest<u8>, base_instantiation_type) as isize),
            -(offset_of!(RegExpTest<u8>, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(RegExpTest<u8>, base_instantiation_type) as isize),
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RegExpTest<u8>, base_instantiation_type))
                    .cast::<RegExpTest<u8>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RegExpTest<u8>, base_instantiation_type))
                    .cast::<RegExpTest<u8>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(RegExpTest<u8>, base_instantiation_type))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().tear_down()
            },
        },
    },
));

static REGEXP_TEST_U8_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable<TestWithContext>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [120],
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
        offsets: [-120, -120, -120],
        offset_to_top: -120,
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().destroy();
                rt::operator_delete(Ptr::new(p0 as *mut u8).sub(120).cast::<rt::c_void>());
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().tear_down()
            },
        },
    },
));
pub static REGEXP_TEST_U8_VTT: rt::Const<[Ptr<rt::Table>; 4]> = rt::Const::new([
    Ptr::new(rt::table!(REGEXP_TEST_U8_VTABLE)),
    Ptr::new(rt::table!(REGEXP_TEST_U8_VTT_TABLES)),
    Ptr::new(rt::table!(REGEXP_TEST_U8_VTT_TABLES, 1)),
    Ptr::new(rt::table!(REGEXP_TEST_U8_VTABLE, 1)),
]);

pub static REGEXP_TEST_U16_VTABLE: rt::Const<(
    rt::VTableOf<RegExpTestVtable<u16>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(RegExpTest<u16>, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RegExpTestVtable::<u16> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithContext>).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithContext>).tear_down() },
            test_body: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithContext>).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            create_string: |p0, p1| rt::pure_virtual(),
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(RegExpTest<u16>, base_instantiation_type) as isize),
            -(offset_of!(RegExpTest<u16>, base_instantiation_type) as isize),
            -(offset_of!(RegExpTest<u16>, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(RegExpTest<u16>, base_instantiation_type) as isize),
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RegExpTest<u16>, base_instantiation_type))
                    .cast::<RegExpTest<u16>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RegExpTest<u16>, base_instantiation_type))
                    .cast::<RegExpTest<u16>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(RegExpTest<u16>, base_instantiation_type))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().tear_down()
            },
        },
    },
));

static REGEXP_TEST_U16_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable<TestWithContext>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [120],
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
        offsets: [-120, -120, -120],
        offset_to_top: -120,
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().destroy();
                rt::operator_delete(Ptr::new(p0 as *mut u8).sub(120).cast::<rt::c_void>());
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().tear_down()
            },
        },
    },
));
pub static REGEXP_TEST_U16_VTT: rt::Const<[Ptr<rt::Table>; 4]> = rt::Const::new([
    Ptr::new(rt::table!(REGEXP_TEST_U16_VTABLE)),
    Ptr::new(rt::table!(REGEXP_TEST_U16_VTT_TABLES)),
    Ptr::new(rt::table!(REGEXP_TEST_U16_VTT_TABLES, 1)),
    Ptr::new(rt::table!(REGEXP_TEST_U16_VTABLE, 1)),
]);

/// Domain over all combinations of regexp flags.
pub unsafe fn arbitrary_flags(ret: Ptr<Domain<Flags<i32, i32, i32>>>) {
    // The unicode and unicode_sets bits are incompatible.
    rt::object!(
        BitFlagCombinationOfImpl,
        bits_supporting_unicode = bit_flag_combination_of(initializer_list::of(&[
            flag::HAS_INDICES,
            flag::GLOBAL,
            flag::IGNORE_CASE,
            flag::MULTILINE,
            flag::STICKY,
            flag::UNICODE,
            flag::DOT_ALL
        ]))
    );
    rt::object!(
        BitFlagCombinationOfImpl,
        bits_supporting_unicode_sets = bit_flag_combination_of(initializer_list::of(&[
            flag::HAS_INDICES,
            flag::GLOBAL,
            flag::IGNORE_CASE,
            flag::MULTILINE,
            flag::STICKY,
            flag::UNICODE_SETS,
            flag::DOT_ALL
        ]))
    );
    rt::object!(
        OneOfImplFlag,
        bits = one_of_flag(
            Ptr::to(&mut rt::scoped(BitFlagCombinationOfImpl::new_copy(bits_supporting_unicode)).0),
            Ptr::to(&mut rt::scoped(BitFlagCombinationOfImpl::new_copy(bits_supporting_unicode_sets)).0)
        )
    );
    rt::local!(flags, MapImplFlag);
    {
        let a = ArbitraryFlagsClosure_2 { _empty: 0 };
        rt::object!(t = OneOfImplFlag::construct_copy(bits));
        map(flags, a, t);
    }
    let _flags = rt::guard(flags);
    // Filter out any other incompatibilities.
    *ret.m() = {
        let a = ArbitraryFlagsClosure { _empty: 0 };
        rt::object!(t = MapImplFlag::construct_copy(flags));
        rt::object!(
            FilterImpl<Flags<i32, i32, i32>>,
            t_2 = filter::<MapImplFlag, ArbitraryFlagsClosure, Flags<i32, i32, i32>, TupleFlagVariant>(a, t)
        );
        Domain::<Flags<i32, i32, i32>>::new::<FilterImpl<Flags<i32, i32, i32>>, CopyableAny>(t_2.cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryFlagsClosure_2 {
    pub _empty: u8,
}

impl ArbitraryFlagsClosure_2 {
    #[inline]
    pub unsafe fn call(&self, bits: Flag) -> Flags<i32, i32, i32> { Flags::from_flag(bits) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryFlagsClosure {
    pub _empty: u8,
}

impl ArbitraryFlagsClosure {
    #[inline]
    pub unsafe fn call(&self, f: Flags<i32, i32, i32>) -> bool { RegExp::verify_flags(f) }
}

/// Domain over bytes for a test string to test regular expressions on.
/// The resulting strings will consist of a fixed example, simple strings
/// of just a, b and space, strings with printable ascii characters and
/// strings with arbitrary characters.
pub unsafe fn arbitrary_bytes<T: Copy>(ret: Ptr<Domain<vector<T, allocator<T>>>>, example: Ptr<vector<T, allocator<T>>>)
where
    DomainModel<ElementOfImpl<vector<T, allocator<T>>>, vector<T, allocator<T>>>:
        rt::Destroy + New<ElementOfImpl<vector<T, allocator<T>>>>,
    VectorConstructTransaction<
        vector<T, allocator<T>>,
        allocator<vector<T, allocator<T>>>,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
    >: rt::Destroy,
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy,
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    DomainModel<
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >,
        T,
    >: rt::Destroy
        + Construct<
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >,
        >,
    MapImpl<
        ArbitraryBytesClosure<T>,
        OneOfImplI8,
        T,
        TupleI8Variant,
        TupleOneOfImpl<OneOfImplI8>,
        vector<T, allocator<T>>,
    >: rt::Destroy,
    DomainModel<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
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
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
        >,
    DomainModel<
        MapImpl<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            T,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<T, allocator<T>>,
        >,
        T,
    >: rt::Destroy
        + Construct<
            MapImpl<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >,
        >,
    MapImpl<
        ArbitraryBytesClosure<T>,
        InRangeImpl<i8>,
        T,
        TupleI8,
        TupleInRangeImpl<InRangeImpl<i8>>,
        vector<T, allocator<T>>,
    >: rt::Destroy,
    DomainModel<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8, allocator<TupleI8>>,
        >,
        vector<T, allocator<T>>,
    >: rt::Destroy
        + Construct<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
        >,
    DomainModel<ArbitraryImpl<T>, T>: rt::Destroy + New<ArbitraryImpl<T>>,
    DomainModel<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            ArbitraryImpl<T>,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional<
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
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
        >,
    ArbitraryImpl<T>: rt::Destroy,
    VectorConstructTransaction<
        DictionaryEntry<vector<T, allocator<T>>>,
        allocator<DictionaryEntry<vector<T, allocator<T>>>>,
        vector<DictionaryEntry<vector<T, allocator<T>>>, allocator<DictionaryEntry<vector<T, allocator<T>>>>>,
    >: rt::Destroy,
    DomainModel<
        OneOfImpl<
            ElementOfImpl<vector<T, allocator<T>>>,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            vector<T, allocator<T>>,
        >,
        vector<T, allocator<T>>,
    >: rt::Destroy
        + Construct<
            OneOfImpl<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8, allocator<TupleI8>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                vector<T, allocator<T>>,
            >,
        > + memory::Construct<
            OneOfImpl<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8, allocator<TupleI8>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                vector<T, allocator<T>>,
            >,
        >,
    ElementOfImpl<vector<T, allocator<T>>>: rt::Destroy,
    SequenceContainerOfImpl<
        vector<T, allocator<T>>,
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >,
        list<TupleI8Variant, allocator<TupleI8Variant>>,
    >: rt::Destroy,
    SequenceContainerOfImpl<
        vector<T, allocator<T>>,
        MapImpl<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            T,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<T, allocator<T>>,
        >,
        list<TupleI8, allocator<TupleI8>>,
    >: rt::Destroy,
    SequenceContainerOfImpl<
        vector<T, allocator<T>>,
        ArbitraryImpl<T>,
        vector<T, allocator<T>>,
        ContainerDictionary<vector<T, allocator<T>>>,
        optional<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >,
    >: rt::Destroy,
    unique_ptr<
        DomainModel<
            OneOfImpl<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8, allocator<TupleI8>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                vector<T, allocator<T>>,
            >,
            vector<T, allocator<T>>,
        >,
        default_delete<
            DomainModel<
                OneOfImpl<
                    ElementOfImpl<vector<T, allocator<T>>>,
                    SequenceContainerOfImpl<
                        vector<T, allocator<T>>,
                        MapImpl<
                            ArbitraryBytesClosure<T>,
                            OneOfImplI8,
                            T,
                            TupleI8Variant,
                            TupleOneOfImpl<OneOfImplI8>,
                            vector<T, allocator<T>>,
                        >,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                    >,
                    SequenceContainerOfImpl<
                        vector<T, allocator<T>>,
                        MapImpl<
                            ArbitraryBytesClosure<T>,
                            InRangeImpl<i8>,
                            T,
                            TupleI8,
                            TupleInRangeImpl<InRangeImpl<i8>>,
                            vector<T, allocator<T>>,
                        >,
                        list<TupleI8, allocator<TupleI8>>,
                    >,
                    SequenceContainerOfImpl<
                        vector<T, allocator<T>>,
                        ArbitraryImpl<T>,
                        vector<T, allocator<T>>,
                        ContainerDictionary<vector<T, allocator<T>>>,
                        optional<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_move_base<
                                DictionaryEntry<vector<T, allocator<T>>>,
                                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                            >,
                        >,
                    >,
                    vector<T, allocator<T>>,
                >,
                vector<T, allocator<T>>,
            >,
        >,
    >: rt::Destroy,
    OneOfImpl<
        ElementOfImpl<vector<T, allocator<T>>>,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
        >,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8, allocator<TupleI8>>,
        >,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            ArbitraryImpl<T>,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >,
        vector<T, allocator<T>>,
    >: rt::Destroy,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::New + NewCopy + NewMove,
    Ptr<vector<T, allocator<T>>>:
        ConstructAtChunkSourceChunk<Ptr<vector<T, allocator<T>>>, Ptr<vector<T, allocator<T>>>, 0, 0, false>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>:
        functional::New + NewCopy + NewMove,
    __optional_move_assign_base<T>: crate::lib::optional::New,
{
    let signed_to_unsigned = ArbitraryBytesClosure::<T> { _empty: 0, _of: PhantomData };
    rt::object!(
        ElementOfImpl<vector<T, allocator<T>>>,
        just_example = just_vector::<T>(Ptr::to(&mut rt::scoped(vector::new_copy(example)).0))
    );
    rt::local!(
        simple_char,
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >
    );
    {
        rt::object!(InRangeImpl<i8>, t = in_range::<i8>(b'a' as i8, b'b' as i8));
        rt::object!(ElementOfImpl<i8>, t_2 = just::<i8>(b' ' as i8));
        rt::object!(OneOfImplI8, t_3 = one_of_i8(t, t_2));
        map(simple_char, signed_to_unsigned, t_3);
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
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
        >
    );
    {
        rt::object!(
            t = MapImpl::<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >::construct_copy(simple_char)
        );
        rt::object!(
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
            t_2 = container_of::<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                bool,
                optional_2<bool>,
            >(t)
        );
        SequenceContainerOfImpl::construct_copy(&simple_chars, t_2.with_max_size(10));
    }
    let _simple_chars = rt::guard(simple_chars);
    rt::local!(
        printable_char,
        MapImpl<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            T,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<T, allocator<T>>,
        >
    );
    {
        rt::object!(InRangeImpl<i8>, t = printable_ascii_char());
        map(printable_char, signed_to_unsigned, t);
    }
    let _printable_char = rt::guard(printable_char);
    rt::local!(
        printable_chars,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8, allocator<TupleI8>>,
        >
    );
    {
        rt::object!(
            t = MapImpl::<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >::construct_copy(printable_char)
        );
        rt::object!(
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
            t_2 = container_of::<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
                bool,
                optional_2<bool>,
            >(t)
        );
        SequenceContainerOfImpl::construct_copy(&printable_chars, t_2.with_max_size(10));
    }
    let _printable_chars = rt::guard(printable_chars);
    rt::local!(
        arbitrary_chars,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            ArbitraryImpl<T>,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >
    );
    {
        rt::object!(ArbitraryImpl<T>, t = arbitrary::<T>());
        rt::object!(
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            t_2 = container_of_vector::<T>(t)
        );
        arbitrary_chars.construct_copy(t_2.with_max_size(10));
    }
    let _arbitrary_chars = rt::guard(arbitrary_chars);
    *ret.m() = {
        rt::scoped!(
            ElementOfImpl<vector<T, allocator<T>>>,
            t = <ElementOfImpl<vector<T, allocator<T>>>>::new_copy_vector_element_of_impl(just_example)
        );
        rt::object!(
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
            t_2 = <SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >>::construct_copy(simple_chars)
        );
        rt::object!(
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
            t_3 = <SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >>::construct_copy(printable_chars)
        );
        rt::object!(
            t_4 = SequenceContainerOfImpl::<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >::construct_copy(arbitrary_chars)
        );
        rt::object!(
            OneOfImpl<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8, allocator<TupleI8>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                vector<T, allocator<T>>,
            >,
            t_5 = one_of::<T>(t.p(), t_2, t_3, t_4)
        );
        Domain::<vector<T, allocator<T>>>::new::<
            OneOfImpl<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8, allocator<TupleI8>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                vector<T, allocator<T>>,
            >,
            variant<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
        >(t_5.cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryBytesClosure<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl ArbitraryBytesClosure<u8> {
    #[inline]
    pub unsafe fn call(&self, cr: i8) -> u8 { cr as u8 }
}

impl ArbitraryBytesClosure<u16> {
    #[inline]
    pub unsafe fn call(&self, cr: i8) -> u16 { cr as u16 }
}

rt::forward!(ArbitraryBytesClosure<u8> as Call<u8>: call(&self, cr: i8) -> u8 = Self::call);
rt::forward!(ArbitraryBytesClosure<u16> as Call<u16>: call(&self, cr: i8) -> u16 = Self::call);

pub unsafe fn arbitrary_one_bytes(ret: Ptr<Domain<vector<u8, allocator<u8>>>>) {
    arbitrary_bytes(
        ret,
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<u8>::of(&[
                b'f', b'o', b'o', b'b', b'a', b'r',
            ])))
            .0,
        ),
    );
}

pub unsafe fn arbitrary_two_bytes(ret: Ptr<Domain<vector<u16, allocator<u16>>>>) {
    arbitrary_bytes(
        ret,
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                b'f' as u16,
                0xD83D,
                0xDCA9,
                b'b' as u16,
                b'a' as u16,
                0x2603,
            ])))
            .0,
        ),
    );
}

pub trait CreateString<T>: Sized {
    unsafe fn create_string(&self, test_input: Vector<T>) -> Handle_2<String>;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpOneByteTest {
    pub base_fixture: TestWithContext,
    pub context: Local<Context>,
    pub isolate: Ptr<Isolate>,
    pub i_isolate: Ptr<isolate::Isolate>,
    pub factory: Ptr<Factory>,
    pub base_instantiation_type: PerFuzzTestFixture,
}

rt::derives!(RegExpOneByteTest, base_fixture: TestWithContext);

impl RegExpOneByteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().m() =
            PerFuzzTestFixture::new();
        self.construct_base(REGEXP_ONE_BYTE_TEST_VTT.p().cast());
    }

    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.p().cast::<RegExpTest<u8>>().construct_base(vtt.add(1));
        *self.p().cast::<Ptr<rt::Table>>().m() = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(5);
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<RegExpOneByteTestVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(REGEXP_ONE_BYTE_TEST_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.p().cast::<RegExpTest<u8>>().destroy_base(vtt.add(1));
    }

    #[inline]
    pub unsafe fn create_string(&self, test_input: Vector<u8>) -> Handle_2<String> {
        self.factory.new_string_from_one_byte(test_input, AllocationType::Young).to_handle_checked()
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
    pub create_string: unsafe fn(*mut RegExpOneByteTest, Vector<u8>) -> Handle_2<String>,
}

pub static REGEXP_ONE_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTableOf<RegExpOneByteTestVtable, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(RegExpOneByteTest, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RegExpOneByteTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithContext>).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithContext>).tear_down() },
            test_body: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithContext>).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            create_string: |p0, p1| unsafe { (*p0).create_string(p1) },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(RegExpOneByteTest, base_instantiation_type) as isize),
            -(offset_of!(RegExpOneByteTest, base_instantiation_type) as isize),
            -(offset_of!(RegExpOneByteTest, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(RegExpOneByteTest, base_instantiation_type) as isize),
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RegExpOneByteTest, base_instantiation_type))
                    .cast::<RegExpOneByteTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RegExpOneByteTest, base_instantiation_type))
                    .cast::<RegExpOneByteTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(RegExpOneByteTest, base_instantiation_type))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().tear_down()
            },
        },
    },
));

static REGEXP_ONE_BYTE_TEST_VTT_TABLES: rt::Const<(
    rt::VTableOf<RegExpTestVtable<u8>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
    rt::VTableOf<GoogleTestFixtureAdapterVtable<TestWithContext>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [120],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RegExpTestVtable::<u8> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithContext>).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithContext>).tear_down() },
            test_body: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithContext>).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            create_string: |p0, p1| rt::pure_virtual(),
        },
    },
    rt::VTableOf {
        offsets: [-120, -120, -120],
        offset_to_top: -120,
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RegExpTest<u8>, base_instantiation_type))
                    .cast::<RegExpTest<u8>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RegExpTest<u8>, base_instantiation_type))
                    .cast::<RegExpTest<u8>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(RegExpTest<u8>, base_instantiation_type))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().tear_down()
            },
        },
    },
    rt::VTableOf {
        offsets: [120],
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
        offsets: [-120, -120, -120],
        offset_to_top: -120,
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().destroy();
                rt::operator_delete(Ptr::new(p0 as *mut u8).sub(120).cast::<rt::c_void>());
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().tear_down()
            },
        },
    },
));
pub static REGEXP_ONE_BYTE_TEST_VTT: rt::Const<[Ptr<rt::Table>; 6]> = rt::Const::new([
    Ptr::new(rt::table!(REGEXP_ONE_BYTE_TEST_VTABLE)),
    Ptr::new(rt::table!(REGEXP_ONE_BYTE_TEST_VTT_TABLES)),
    Ptr::new(rt::table!(REGEXP_ONE_BYTE_TEST_VTT_TABLES, 2)),
    Ptr::new(rt::table!(REGEXP_ONE_BYTE_TEST_VTT_TABLES, 3)),
    Ptr::new(rt::table!(REGEXP_ONE_BYTE_TEST_VTT_TABLES, 1)),
    Ptr::new(rt::table!(REGEXP_ONE_BYTE_TEST_VTABLE, 1)),
]);

rt::forward!(RegExpOneByteTest as CreateString<u8>: create_string(&self, test_input: Vector<u8>) -> Handle_2<String> = Self::create_string);

pub static FUZZTEST_REG_REGEXP_ONE_BYTE_TEST_RUN_REGEXP: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_regexp_one_byte_test_run_regexp() {
    _ = {
        rt::temp!(t, string);
        rt::temp!(t_6, string);
        rt::temp!(t_7, string);
        rt::temp!(t_2, RegistrationDefaultRegistrationBase<RegExpOneByteTest, rt::MemberFn, DefaultRegistrationBaseI8U8>);
        rt::temp!(t_3, InGrammarImpl);
        rt::temp!(t_4, Domain<Flags<i32, i32, i32>>);
        rt::temp!(t_5, Domain<vector<u8, allocator<u8>>>);
        rt::temp!(t_8, Registration<RegExpOneByteTest, rt::MemberFn, RegistrationWithDomainsBase<TupleStringBasicStringFlagsU8>>);
        *Ptr::to(&mut RegistrationToken { _empty: 0 }).assign::<RegistrationWithDomainsBase<TupleStringBasicStringFlagsU8>, RegExpOneByteTest, TupleStringBasicStringFlagsU8, InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<u8, allocator<u8>>>, ASTNode, CopyableAny, CopyableAny, (), (), unsafe fn(*mut TupleStringBasicStringFlagsU8, *mut TypedDomainConcept<TupleStringBasicStringFlagsU8>, BitGenRef), unsafe fn(*mut TupleStringBasicStringFlagsU8, *const TypedDomainConcept<TupleStringBasicStringFlagsU8>, *const CopyableAny), _, _>({
            *t.p().m() = string::with_value(c"RegExpOneByteTest".p(), rt::zeroed!(allocator<i8>));
            let a = t.live();
            *t_6.p().m() = string::with_value(c"RunRegExp".p(), rt::zeroed!(allocator<i8>));
            let a_2 = t_6.live();
            *t_7.p().m() = string::with_value(c"../../test/unittests/regexp/regexp-fuzzer.cc".p(), rt::zeroed!(allocator<i8>));
            get_registration_with_fixture::<RegExpOneByteTest, DefaultRegistrationBaseI8U8>(t_2.p(), a, a_2, t_7.live(), 162, rt::MemberFn::new(RegExpTest::<u8>::run_regexp_plain as unsafe fn(*mut RegExpTest<u8>, *const string, *const Flags<i32, i32, i32>, *const vector<u8, allocator<u8>>)));
            t_2.live().with_domains_move(t_8.p(), {
                in_pattern_grammar(t_3.p());
                t_3.live()
            }, {
                arbitrary_flags(t_4.p());
                t_4.live()
            }, {
                arbitrary_one_bytes(t_5.p());
                t_5.live()
            });
            t_8.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTwoByteTest {
    pub base_fixture: TestWithContext,
    pub context: Local<Context>,
    pub isolate: Ptr<Isolate>,
    pub i_isolate: Ptr<isolate::Isolate>,
    pub factory: Ptr<Factory>,
    pub base_instantiation_type: PerFuzzTestFixture,
}

rt::derives!(RegExpTwoByteTest, base_fixture: TestWithContext);

impl RegExpTwoByteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().m() =
            PerFuzzTestFixture::new();
        self.construct_base(REGEXP_TWO_BYTE_TEST_VTT.p().cast());
    }

    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.p().cast::<RegExpTest<u16>>().construct_base(vtt.add(1));
        *self.p().cast::<Ptr<rt::Table>>().m() = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(5);
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<RegExpTwoByteTestVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(REGEXP_TWO_BYTE_TEST_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.p().cast::<RegExpTest<u16>>().destroy_base(vtt.add(1));
    }

    #[inline]
    pub unsafe fn create_string(&self, test_input: Vector<u16>) -> Handle_2<String> {
        self.factory.new_string_from_two_byte(test_input, AllocationType::Young).to_handle_checked()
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
    pub create_string: unsafe fn(*mut RegExpTwoByteTest, Vector<u16>) -> Handle_2<String>,
}

pub static REGEXP_TWO_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTableOf<RegExpTwoByteTestVtable, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(RegExpTwoByteTest, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RegExpTwoByteTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithContext>).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithContext>).tear_down() },
            test_body: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithContext>).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            create_string: |p0, p1| unsafe { (*p0).create_string(p1) },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(RegExpTwoByteTest, base_instantiation_type) as isize),
            -(offset_of!(RegExpTwoByteTest, base_instantiation_type) as isize),
            -(offset_of!(RegExpTwoByteTest, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(RegExpTwoByteTest, base_instantiation_type) as isize),
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RegExpTwoByteTest, base_instantiation_type))
                    .cast::<RegExpTwoByteTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RegExpTwoByteTest, base_instantiation_type))
                    .cast::<RegExpTwoByteTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(RegExpTwoByteTest, base_instantiation_type))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().tear_down()
            },
        },
    },
));

static REGEXP_TWO_BYTE_TEST_VTT_TABLES: rt::Const<(
    rt::VTableOf<RegExpTestVtable<u16>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
    rt::VTableOf<GoogleTestFixtureAdapterVtable<TestWithContext>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [120],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RegExpTestVtable::<u16> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithContext>).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithContext>).tear_down() },
            test_body: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithContext>).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            create_string: |p0, p1| rt::pure_virtual(),
        },
    },
    rt::VTableOf {
        offsets: [-120, -120, -120],
        offset_to_top: -120,
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RegExpTest<u16>, base_instantiation_type))
                    .cast::<RegExpTest<u16>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RegExpTest<u16>, base_instantiation_type))
                    .cast::<RegExpTest<u16>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(RegExpTest<u16>, base_instantiation_type))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().tear_down()
            },
        },
    },
    rt::VTableOf {
        offsets: [120],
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
        offsets: [-120, -120, -120],
        offset_to_top: -120,
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().destroy();
                rt::operator_delete(Ptr::new(p0 as *mut u8).sub(120).cast::<rt::c_void>());
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithContext>>().tear_down()
            },
        },
    },
));
pub static REGEXP_TWO_BYTE_TEST_VTT: rt::Const<[Ptr<rt::Table>; 6]> = rt::Const::new([
    Ptr::new(rt::table!(REGEXP_TWO_BYTE_TEST_VTABLE)),
    Ptr::new(rt::table!(REGEXP_TWO_BYTE_TEST_VTT_TABLES)),
    Ptr::new(rt::table!(REGEXP_TWO_BYTE_TEST_VTT_TABLES, 2)),
    Ptr::new(rt::table!(REGEXP_TWO_BYTE_TEST_VTT_TABLES, 3)),
    Ptr::new(rt::table!(REGEXP_TWO_BYTE_TEST_VTT_TABLES, 1)),
    Ptr::new(rt::table!(REGEXP_TWO_BYTE_TEST_VTABLE, 1)),
]);

rt::forward!(RegExpTwoByteTest as CreateString<u16>: create_string(&self, test_input: Vector<u16>) -> Handle_2<String> = Self::create_string);

pub static FUZZTEST_REG_REGEXP_TWO_BYTE_TEST_RUN_REGEXP: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_regexp_two_byte_test_run_regexp() {
    _ = {
        rt::temp!(t, string);
        rt::temp!(t_6, string);
        rt::temp!(t_7, string);
        rt::temp!(t_2, RegistrationDefaultRegistrationBase<RegExpTwoByteTest, rt::MemberFn, DefaultRegistrationBaseI8U16>);
        rt::temp!(t_3, InGrammarImpl);
        rt::temp!(t_4, Domain<Flags<i32, i32, i32>>);
        rt::temp!(t_5, Domain<vector<u16, allocator<u16>>>);
        rt::temp!(t_8, Registration<RegExpTwoByteTest, rt::MemberFn, RegistrationWithDomainsBase<TupleStringBasicStringFlagsU16>>);
        *Ptr::to(&mut RegistrationToken { _empty: 0 }).assign::<RegistrationWithDomainsBase<TupleStringBasicStringFlagsU16>, RegExpTwoByteTest, TupleStringBasicStringFlagsU16, InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<u16, allocator<u16>>>, ASTNode, CopyableAny, CopyableAny, (), (), unsafe fn(*mut TupleStringBasicStringFlagsU16, *mut TypedDomainConcept<TupleStringBasicStringFlagsU16>, BitGenRef), unsafe fn(*mut TupleStringBasicStringFlagsU16, *const TypedDomainConcept<TupleStringBasicStringFlagsU16>, *const CopyableAny), _, _>({
            *t.p().m() = string::with_value(c"RegExpTwoByteTest".p(), rt::zeroed!(allocator<i8>));
            let a = t.live();
            *t_6.p().m() = string::with_value(c"RunRegExp".p(), rt::zeroed!(allocator<i8>));
            let a_2 = t_6.live();
            *t_7.p().m() = string::with_value(c"../../test/unittests/regexp/regexp-fuzzer.cc".p(), rt::zeroed!(allocator<i8>));
            get_registration_with_fixture::<RegExpTwoByteTest, DefaultRegistrationBaseI8U16>(t_2.p(), a, a_2, t_7.live(), 174, rt::MemberFn::new(RegExpTest::<u16>::run_regexp_plain as unsafe fn(*mut RegExpTest<u16>, *const string, *const Flags<i32, i32, i32>, *const vector<u16, allocator<u16>>)));
            t_2.live().with_domains_move(t_8.p(), {
                in_pattern_grammar(t_3.p());
                t_3.live()
            }, {
                arbitrary_flags(t_4.p());
                t_4.live()
            }, {
                arbitrary_two_bytes(t_5.p());
                t_5.live()
            });
            t_8.live()
        })
    };
}
