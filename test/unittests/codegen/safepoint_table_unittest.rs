// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/safepoint-table-unittest.cc

use std::ptr;
use crate::lib::algorithm::copy;
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::list;
use crate::lib::memory::{
    UniquePtrSafepointTableTestBasicTest, UniquePtrSafepointTableTestBiggerTest,
    UniquePtrSafepointTableTestCreatePatchTest, UniquePtrSafepointTableTestDecodeSafepointEntryTest,
    UniquePtrSafepointTableTestEncodeSafepointEntryTest, UniquePtrSafepointTableTestNoTaggedSlotsTest, allocator,
    default_delete, make_unique, unique_ptr,
};
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::string::string;
use crate::lib::tree::{__tree_node_2, ne_tree_const_iterator};
use crate::lib::tuple::TupleListList;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::Vector;
use crate::src::codegen::assembler::{AssemblerBuffer, AssemblerOptions, BuiltinCallJumpMode};
use crate::src::codegen::safepoint_table::{
    SafepointTable, SafepointTableBuilder, SafepointTableBuilderSafepoint, compare_and_create_xor_patch,
    decode_safepoint_entry_no_update_tagged_slots, decode_safepoint_entry_update_tagged_slots, encode_safepoint_entry,
};
use crate::src::codegen::safepoint_table_base::SafepointEntryBase;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::globals::{BITS_PER_BYTE, MAX_UINT32_STATIC};
use crate::src::flags::flags::FlagValues;
use crate::src::utils::bit_vector::{BitVector, GrowableBitVector};
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::lib::tuple::{TupleI32Set, TupleI32SetAssociativeContainerOfImpl};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_zone;
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{in_range, set_of};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter, GoogleTestFixtureAdapterVtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::AssociativeContainerOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixtureVtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBase2, Registration, RegistrationI32Set, RegistrationWithDomainsBase,
    get_registration_with_fixture,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2,
    expect_eq_3, expect_eq_6, expect_false, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTestCreatePatchTest {
    pub base: TestWithZone,
}

rt::derives!(SafepointTableTestCreatePatchTest, base: TestWithZone);

impl SafepointTableTestCreatePatchTest {
    pub unsafe fn test_body(&self) {
        let size: i32 = 200;
        const { assert!(200 >= size_of::<usize>() * 3 * BITS_PER_BYTE as usize) };
        rt::local!(empty = GrowableBitVector::construct_with_length(0, self.zone()));
        rt::local!(u = GrowableBitVector::construct_with_length(size, self.zone()));
        rt::local!(v = GrowableBitVector::construct_with_length(size, self.zone()));
        rt::local!(w = GrowableBitVector::construct_with_length(size, self.zone()));
        (*u).add(80, self.zone());
        (*v).add(80, self.zone());
        (*w).add(5, self.zone());
        let mut common_prefix_bits: u32 = 0;
        let mut patch = compare_and_create_xor_patch(self.zone(), u, v, common_prefix_bits.p());
        expect_eq_3!(
            MAX_UINT32_STATIC.p(),
            common_prefix_bits.p(),
            c"kMaxUInt32",
            c"common_prefix_bits",
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            30
        );
        expect_eq_6!(
            Ptr::null(),
            patch,
            BitVector,
            c"patch",
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            31
        );
        // Difference to empty vector.
        patch = compare_and_create_xor_patch(self.zone(), empty, v, common_prefix_bits.p());
        expect_eq_3!(
            Ptr::to(&mut 80),
            common_prefix_bits.p(),
            c"80u",
            c"common_prefix_bits",
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            35
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut patch.length()),
            i32,
            i32,
            c"1",
            c"patch->length()",
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            36
        );
        expect_true!(
            patch.contains(0),
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            c"patch->Contains(0)",
            37
        );
        // Empty vector's difference to a non-empty vector.
        patch = compare_and_create_xor_patch(self.zone(), u, empty, common_prefix_bits.p());
        expect_eq_3!(
            Ptr::to(&mut 80),
            common_prefix_bits.p(),
            c"80u",
            c"common_prefix_bits",
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            41
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut patch.length()),
            i32,
            i32,
            c"1",
            c"patch->length()",
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            42
        );
        expect_true!(
            patch.contains(0),
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            c"patch->Contains(0)",
            43
        );
        // Difference 0->1 near the beginning.
        patch = compare_and_create_xor_patch(self.zone(), empty, w, common_prefix_bits.p());
        expect_eq_3!(
            Ptr::to(&mut 5),
            common_prefix_bits.p(),
            c"5u",
            c"common_prefix_bits",
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            47
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut patch.length()),
            i32,
            i32,
            c"1",
            c"patch->length()",
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            48
        );
        expect_true!(
            patch.contains(0),
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            c"patch->Contains(0)",
            49
        );
        // Difference in the middle of the second word.
        (*v).add(81, self.zone());
        (*v).add(191, self.zone());
        patch = compare_and_create_xor_patch(self.zone(), u, v, common_prefix_bits.p());
        expect_eq_3!(
            Ptr::to(&mut 81),
            common_prefix_bits.p(),
            c"81u",
            c"common_prefix_bits",
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            55
        );
        expect_eq!(
            Ptr::to(&mut (192 - 81)),
            Ptr::to(&mut patch.length()),
            i32,
            i32,
            c"192 - 81",
            c"patch->length()",
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            56
        );
        expect_true!(
            patch.contains(81 - 81),
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            c"patch->Contains(81 - 81)",
            57
        );
        expect_true!(
            patch.contains(191 - 81),
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            c"patch->Contains(191 - 81)",
            58
        );
        // Now with identical tails and only a small difference in the middle.
        (*v).add(83, self.zone());
        (*u).add(191, self.zone());
        patch = compare_and_create_xor_patch(self.zone(), u, v, common_prefix_bits.p());
        expect_eq_3!(
            Ptr::to(&mut 81),
            common_prefix_bits.p(),
            c"81u",
            c"common_prefix_bits",
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            64
        );
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut patch.length()),
            i32,
            i32,
            c"3",
            c"patch->length()",
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            65
        );
        expect_true!(
            patch.contains(81 - 81),
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            c"patch->Contains(81 - 81)",
            66
        );
        expect_true!(
            patch.contains(83 - 81),
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            c"patch->Contains(83 - 81)",
            67
        );
        // Difference 1->0 at the beginning of the second word.
        (*u).add(64, self.zone());
        patch = compare_and_create_xor_patch(self.zone(), u, v, common_prefix_bits.p());
        expect_eq_3!(
            Ptr::to(&mut 64),
            common_prefix_bits.p(),
            c"64u",
            c"common_prefix_bits",
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            72
        );
        expect_eq!(
            Ptr::to(&mut (84 - 64)),
            Ptr::to(&mut patch.length()),
            i32,
            i32,
            c"84 - 64",
            c"patch->length()",
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            73
        );
        expect_true!(
            patch.contains(64 - 64),
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            c"patch->Contains(64 - 64)",
            74
        );
        expect_false!(
            patch.contains(80 - 64),
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            c"patch->Contains(80 - 64)",
            75
        );
        expect_true!(
            patch.contains(81 - 64),
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            c"patch->Contains(81 - 64)",
            76
        );
        expect_true!(
            patch.contains(83 - 64),
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            c"patch->Contains(83 - 64)",
            77
        );
        // Both contain a very high bit.
        (*u).add(1023, self.zone());
        (*v).add(1023, self.zone());
        patch = compare_and_create_xor_patch(self.zone(), u, v, common_prefix_bits.p());
        expect_eq_3!(
            Ptr::to(&mut 64),
            common_prefix_bits.p(),
            c"64u",
            c"common_prefix_bits",
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            83
        );
        expect_eq!(
            Ptr::to(&mut (84 - 64)),
            Ptr::to(&mut patch.length()),
            i32,
            i32,
            c"84 - 64",
            c"patch->length()",
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            84
        );
        expect_true!(
            patch.contains(64 - 64),
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            c"patch->Contains(64 - 64)",
            85
        );
        expect_true_2!(
            patch.contains(83 - 64),
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            c"patch->Contains(83 - 64)",
            86
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SafepointTableTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CreatePatch".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    17,
                ))
                .0,
            ),
            get_type_id_test_with_zone(),
            SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/safepoint-table-unittest.cc".p(),
                17,
            ),
            SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/safepoint-table-unittest.cc".p(),
                17,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSafepointTableTestCreatePatchTest>(
                    TestFactoryImpl::<SafepointTableTestCreatePatchTest>::new_safepoint_table_test_create_patch_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SafepointTableTestCreatePatchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SAFEPOINT_TABLE_TEST_CREATE_PATCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTestCreatePatchTestVtable {
    pub destroy: unsafe fn(*mut SafepointTableTestCreatePatchTest),
    pub delete: unsafe fn(*mut SafepointTableTestCreatePatchTest),
    pub set_up: unsafe fn(*mut SafepointTableTestCreatePatchTest),
    pub tear_down: unsafe fn(*mut SafepointTableTestCreatePatchTest),
    pub test_body: unsafe fn(*mut SafepointTableTestCreatePatchTest),
    pub setup: unsafe fn(*mut SafepointTableTestCreatePatchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SAFEPOINT_TABLE_TEST_CREATE_PATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<SafepointTableTestCreatePatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SafepointTableTestCreatePatchTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableFuzzTest {
    pub base_fixture: TestWithZone,
    pub base_instantiation_type: PerFuzzTestFixture,
}

rt::derives!(SafepointTableFuzzTest, base_fixture: TestWithZone);

impl SafepointTableFuzzTest {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().m() =
            PerFuzzTestFixture::new();
        self.construct_base(SAFEPOINT_TABLE_FUZZ_TEST_VTT.p().cast());
    }

    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.p().cast::<GoogleTestFixtureAdapter<TestWithZone>>().construct_base(vtt.add(1));
        *self.p().cast::<Ptr<rt::Table>>().m() = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SafepointTableFuzzTestVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(SAFEPOINT_TABLE_FUZZ_TEST_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.p().cast::<GoogleTestFixtureAdapter<TestWithZone>>().destroy_base(vtt.add(1));
    }

    #[inline]
    pub unsafe fn test_xor_patch(&self, bits_a: Ptr<SetI32AllocatorI32>, bits_b: Ptr<SetI32AllocatorI32>) {
        rt::local!(a = GrowableBitVector::construct());
        let begin = bits_a.begin_2();
        let end = bits_a.end_2();
        while ne_tree_const_iterator(begin, end) {
            let mut bit = *begin.deref();
            (*a).add(bit, self.zone());
            begin.inc();
        }
        rt::local!(b = GrowableBitVector::construct());
        let begin_2 = bits_b.begin_2();
        let end_2 = bits_b.end_2();
        while ne_tree_const_iterator(begin_2, end_2) {
            let mut bit = *begin_2.deref();
            (*b).add(bit, self.zone());
            begin_2.inc();
        }
        let mut common_prefix_bits: u32 = 0;
        let xor_patch = compare_and_create_xor_patch(self.zone(), b, a, common_prefix_bits.p());
        rt::object!(patched_a = SetI32AllocatorI32::construct_copy(bits_a));
        if !xor_patch.is_null() {
            // Apply patch to `patched_a`. That should result in `b`.
            let begin_3 = xor_patch.begin();
            let end_3 = xor_patch.end();
            while !begin_3.eq(end_3.base.p()) {
                let mut bit = begin_3.deref();
                bit = bit.wrapping_add(common_prefix_bits as i32);
                if patched_a.erase_value::<__tree_node_2<i32>>(bit.p()) == 0 {
                    patched_a.insert_copy(bit.p());
                }
                begin_3.inc();
            }
        } else {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"kMaxUInt32".p(), c"common_prefix_bits".p(), MAX_UINT32_STATIC.p(), common_prefix_bits.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".p(),
                        110,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_set::<i32, __tree_node_2<i32>>(c"patched_a".p(), c"bits_b".p(), patched_a, bits_b));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/codegen/safepoint-table-unittest.cc".p(),
                    113,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }

    pub unsafe fn test_xor_patch_plain(p0: *mut Self, p1: *const SetI32AllocatorI32, p2: *const SetI32AllocatorI32) {
        (*p0).test_xor_patch(Ptr::new(p1), Ptr::new(p2))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableFuzzTestVtable {
    pub destroy: unsafe fn(*mut SafepointTableFuzzTest),
    pub delete: unsafe fn(*mut SafepointTableFuzzTest),
    pub set_up: unsafe fn(*mut SafepointTableFuzzTest),
    pub tear_down: unsafe fn(*mut SafepointTableFuzzTest),
    pub test_body: unsafe fn(*mut SafepointTableFuzzTest),
    pub setup: unsafe fn(*mut SafepointTableFuzzTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SAFEPOINT_TABLE_FUZZ_TEST_VTABLE: rt::Const<(
    rt::VTableOf<SafepointTableFuzzTestVtable, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(SafepointTableFuzzTest, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SafepointTableFuzzTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithZone>).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithZone>).tear_down() },
            test_body: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithZone>).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(SafepointTableFuzzTest, base_instantiation_type) as isize),
            -(offset_of!(SafepointTableFuzzTest, base_instantiation_type) as isize),
            -(offset_of!(SafepointTableFuzzTest, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(SafepointTableFuzzTest, base_instantiation_type) as isize),
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(SafepointTableFuzzTest, base_instantiation_type))
                    .cast::<SafepointTableFuzzTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(SafepointTableFuzzTest, base_instantiation_type))
                    .cast::<SafepointTableFuzzTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(SafepointTableFuzzTest, base_instantiation_type))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithZone>>().set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(120).cast::<GoogleTestFixtureAdapter<TestWithZone>>().tear_down()
            },
        },
    },
));

static SAFEPOINT_TABLE_FUZZ_TEST_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable<TestWithZone>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [120],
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
        offsets: [-120, -120, -120],
        offset_to_top: -120,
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
pub static SAFEPOINT_TABLE_FUZZ_TEST_VTT: rt::Const<[Ptr<rt::Table>; 4]> = rt::Const::new([
    Ptr::new(rt::table!(SAFEPOINT_TABLE_FUZZ_TEST_VTABLE)),
    Ptr::new(rt::table!(SAFEPOINT_TABLE_FUZZ_TEST_VTT_TABLES)),
    Ptr::new(rt::table!(SAFEPOINT_TABLE_FUZZ_TEST_VTT_TABLES, 1)),
    Ptr::new(rt::table!(SAFEPOINT_TABLE_FUZZ_TEST_VTABLE, 1)),
]);

pub static FUZZTEST_REG_SAFEPOINT_TABLE_FUZZ_TEST_TEST_XOR_PATCH: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_safepoint_table_fuzz_test_test_xor_patch() {
    _ = {
        rt::temp!(t, string);
        rt::temp!(t_7, string);
        rt::temp!(t_8, string);
        rt::temp!(t_2, RegistrationI32Set);
        rt::temp!(t_4, InRangeImpl<i32>);
        rt::temp!(t_3, AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>);
        rt::temp!(t_6, InRangeImpl<i32>);
        rt::temp!(t_5, AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>);
        rt::temp!(t_9, Registration<SafepointTableFuzzTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32Set>>);
        *Ptr::to(&mut RegistrationToken { _empty: 0 }).assign_i32_set({
            *t.p().m() = string::with_value(c"SafepointTableFuzzTest".p(), rt::zeroed!(allocator<i8>));
            let a = t.live();
            *t_7.p().m() = string::with_value(c"TestXorPatch".p(), rt::zeroed!(allocator<i8>));
            let a_2 = t_7.live();
            *t_8.p().m() = string::with_value(c"../../test/unittests/codegen/safepoint-table-unittest.cc".p(), rt::zeroed!(allocator<i8>));
            get_registration_with_fixture::<SafepointTableFuzzTest, DefaultRegistrationBase2<SetI32AllocatorI32, SetI32AllocatorI32>>(t_2.p(), a, a_2, t_8.live(), 117, rt::MemberFn::new(SafepointTableFuzzTest::test_xor_patch_plain as unsafe fn(*mut SafepointTableFuzzTest, *const SetI32AllocatorI32, *const SetI32AllocatorI32)));
            t_2.live().with_domains_move::<AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>, AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>, TupleI32Set, TupleListList<list<i32, allocator<i32>>>, TupleI32SetAssociativeContainerOfImpl>(t_9.p(), {
                in_range(t_4.p(), 0, 1 << 16);
                set_of(t_3.p(), t_4.live());
                t_3.live()
            }, {
                in_range(t_6.p(), 0, 1 << 16);
                set_of(t_5.p(), t_6.live());
                t_5.live()
            });
            t_9.live()
        })
    };
}

pub unsafe fn contains(bit_vector: Vector<u8>, bit: i32) -> bool {
    let byte_index = (bit / BITS_PER_BYTE) as usize;
    let bit_index = (bit % BITS_PER_BYTE) as usize;
    if byte_index >= bit_vector.size() {
        return false;
    }
    (*bit_vector.index(byte_index) as i32 & 1i32.wrapping_shl(bit_index as u32)) != 0
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTestNoTaggedSlotsTest {
    pub base: TestWithZone,
}

rt::derives!(SafepointTableTestNoTaggedSlotsTest, base: TestWithZone);

impl SafepointTableTestNoTaggedSlotsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(builder = SafepointTableBuilder::construct(self.zone()));
        rt::object!(
            assembler = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                unique_ptr::new()
            )
        );
        // Define a few safepoints, but without any tagged slots. They can all get
        // deduplicated to an empty entry.
        {
            rt::object!(SafepointTableBuilderSafepoint, t = builder.define_safepoint(assembler, 10));
        }
        {
            rt::object!(SafepointTableBuilderSafepoint, t = builder.define_safepoint(assembler, 20));
        }
        builder.emit(assembler, STACK_SLOT_COUNT);
        rt::scoped!(unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>, fake_code = assembler.release_buffer());
        let instruction_start = fake_code.start().raw() as usize;
        let safepoint_table_start = instruction_start.wrapping_add(builder.safepoint_table_offset() as usize);
        rt::object!(mut table = SafepointTable::for_test(instruction_start, safepoint_table_start));
        expect_eq!(
            STACK_SLOT_COUNT_STATIC.p(),
            Ptr::to(&mut table.stack_slots()),
            i32,
            i32,
            c"kStackSlotCount",
            c"table.stack_slots()",
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            153
        );
        // Make sure the decoder can deal with empty entries.
        let entry = table.find_entry(instruction_start.wrapping_add(1));
        expect_eq_2!(
            entry.tagged_slots().index(0),
            Ptr::to(&mut 0),
            u8,
            i32,
            c"entry.tagged_slots()[0]",
            c"0",
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            156
        );
    }
}

pub static SAFEPOINT_TABLE_TEST_NO_TAGGED_SLOTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_safepoint_table_test_no_tagged_slots_test_test_info() {
    *SAFEPOINT_TABLE_TEST_NO_TAGGED_SLOTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SafepointTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"NoTaggedSlots".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/safepoint-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 131)).0), get_type_id_test_with_zone(), SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(c"../../test/unittests/codegen/safepoint-table-unittest.cc".p(), 131), SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/safepoint-table-unittest.cc".p(), 131), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSafepointTableTestNoTaggedSlotsTest>(TestFactoryImpl::<SafepointTableTestNoTaggedSlotsTest>::new_safepoint_table_test_no_tagged_slots_test())).0).release().cast())
    };
}

pub const STACK_SLOT_COUNT: i32 = 8;

pub static STACK_SLOT_COUNT_STATIC: rt::Const<i32> = rt::Const::new(STACK_SLOT_COUNT);

impl SafepointTableTestNoTaggedSlotsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SAFEPOINT_TABLE_TEST_NO_TAGGED_SLOTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTestNoTaggedSlotsTestVtable {
    pub destroy: unsafe fn(*mut SafepointTableTestNoTaggedSlotsTest),
    pub delete: unsafe fn(*mut SafepointTableTestNoTaggedSlotsTest),
    pub set_up: unsafe fn(*mut SafepointTableTestNoTaggedSlotsTest),
    pub tear_down: unsafe fn(*mut SafepointTableTestNoTaggedSlotsTest),
    pub test_body: unsafe fn(*mut SafepointTableTestNoTaggedSlotsTest),
    pub setup: unsafe fn(*mut SafepointTableTestNoTaggedSlotsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SAFEPOINT_TABLE_TEST_NO_TAGGED_SLOTS_TEST_VTABLE: rt::Const<(
    rt::VTable<SafepointTableTestNoTaggedSlotsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SafepointTableTestNoTaggedSlotsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTestBasicTest {
    pub base: TestWithZone,
}

rt::derives!(SafepointTableTestBasicTest, base: TestWithZone);

impl SafepointTableTestBasicTest {
    pub unsafe fn test_body(&self) {
        rt::object!(builder = SafepointTableBuilder::construct(self.zone()));
        rt::object!(
            assembler = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                unique_ptr::new()
            )
        );
        {
            rt::object!(SafepointTableBuilderSafepoint, sp = builder.define_safepoint(assembler, 0x12f));
            sp.define_tagged_stack_slot(5);
        }
        {
            rt::object!(SafepointTableBuilderSafepoint, t = builder.define_safepoint(assembler, 0x143));
        }
        // No tagged slots.
        builder.emit(assembler, TEST_BODY_STACK_SLOT_COUNT);
        rt::scoped!(unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>, fake_code = assembler.release_buffer());
        let instruction_start = fake_code.start().raw() as usize;
        let safepoint_table_start = instruction_start.wrapping_add(builder.safepoint_table_offset() as usize);
        // Useful for debugging this test.
        let flip_index = move |original_index: i32| (6i32 - 1).wrapping_sub(original_index);
        {
            rt::object!(mut table = SafepointTable::for_test(instruction_start, safepoint_table_start));
            expect_eq!(
                TEST_BODY_STACK_SLOT_COUNT_STATIC.p(),
                Ptr::to(&mut table.stack_slots()),
                i32,
                i32,
                c"kStackSlotCount",
                c"table.stack_slots()",
                c"../../test/unittests/codegen/safepoint-table-unittest.cc",
                198
            );
            let entry = table.find_entry(instruction_start.wrapping_add(0x12f));
            expect_eq!(
                Ptr::to(&mut entry.pc()),
                Ptr::to(&mut 0x12f),
                i32,
                i32,
                c"entry.pc()",
                c"0x12f",
                c"../../test/unittests/codegen/safepoint-table-unittest.cc",
                200
            );
            expect_eq_2!(
                entry.tagged_slots().index(0),
                Ptr::to(&mut 1i32.wrapping_shl(flip_index(5) as u32)),
                u8,
                i32,
                c"entry.tagged_slots()[0]",
                c"1 << flip_index(5)",
                c"../../test/unittests/codegen/safepoint-table-unittest.cc",
                201
            );
        }
        rt::object!(mut table = SafepointTable::for_test(instruction_start, safepoint_table_start));
        let entry = table.find_entry(instruction_start.wrapping_add(0x143));
        expect_eq!(
            Ptr::to(&mut entry.pc()),
            Ptr::to(&mut 0x143),
            i32,
            i32,
            c"entry.pc()",
            c"0x143",
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            207
        );
        expect_eq_2!(
            entry.tagged_slots().index(0),
            Ptr::to(&mut 0),
            u8,
            i32,
            c"entry.tagged_slots()[0]",
            c"0",
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            208
        );
    }
}

pub static SAFEPOINT_TABLE_TEST_BASIC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_safepoint_table_test_basic_test_test_info() {
    *SAFEPOINT_TABLE_TEST_BASIC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SafepointTableTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Basic".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    159,
                ))
                .0,
            ),
            get_type_id_test_with_zone(),
            SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/safepoint-table-unittest.cc".p(),
                159,
            ),
            SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/safepoint-table-unittest.cc".p(),
                159,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSafepointTableTestBasicTest>(
                    TestFactoryImpl::<SafepointTableTestBasicTest>::new_safepoint_table_test_basic_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub const TEST_BODY_STACK_SLOT_COUNT: i32 = 6;

pub static TEST_BODY_STACK_SLOT_COUNT_STATIC: rt::Const<i32> = rt::Const::new(TEST_BODY_STACK_SLOT_COUNT);

impl SafepointTableTestBasicTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SAFEPOINT_TABLE_TEST_BASIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTestBasicTestVtable {
    pub destroy: unsafe fn(*mut SafepointTableTestBasicTest),
    pub delete: unsafe fn(*mut SafepointTableTestBasicTest),
    pub set_up: unsafe fn(*mut SafepointTableTestBasicTest),
    pub tear_down: unsafe fn(*mut SafepointTableTestBasicTest),
    pub test_body: unsafe fn(*mut SafepointTableTestBasicTest),
    pub setup: unsafe fn(*mut SafepointTableTestBasicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SAFEPOINT_TABLE_TEST_BASIC_TEST_VTABLE: rt::Const<(rt::VTable<SafepointTableTestBasicTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SafepointTableTestBasicTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTestBiggerTest {
    pub base: TestWithZone,
}

rt::derives!(SafepointTableTestBiggerTest, base: TestWithZone);

impl SafepointTableTestBiggerTest {
    pub unsafe fn test_body(&self) {
        rt::object!(builder = SafepointTableBuilder::construct(self.zone()));
        rt::object!(
            assembler = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                unique_ptr::new()
            )
        );
        let mut last_updated: i32 = 0;
        let no_deopt = SafepointEntryBase::NO_DEOPT_INDEX;
        let no_trampoline = SafepointEntryBase::NO_TRAMPOLINE_PC;
        // Taken from an example somewhere in mjsunit tests that flushed out bugs:
        rt::local!(test_data, [SafepointTableTestBiggerTestTestBodyData; 15]);
        {
            let mut t = rt::room!([i32; 2]);
            let mut t_2 = rt::room!([i32; 1]);
            let mut t_3 = rt::room!([i32; 1]);
            let mut t_4 = rt::room!([i32; 2]);
            let mut t_5 = rt::room!([i32; 3]);
            let mut t_6 = rt::room!([i32; 1]);
            let mut t_7 = rt::room!([i32; 2]);
            let mut t_8 = rt::room!([i32; 2]);
            let mut t_9 = rt::room!([i32; 3]);
            let mut t_10 = rt::room!([i32; 2]);
            let mut t_11 = rt::room!([i32; 1]);
            let mut t_12 = rt::room!([i32; 1]);
            let mut t_13 = rt::room!([i32; 2]);
            let mut t_14 = rt::room!([i32; 1]);
            test_data.cast::<SafepointTableTestBiggerTestTestBodyData>().construct(
                0xdc,
                3,
                0x6bd,
                initializer_list::<i32>::of({
                    t = [8, 13];
                    t.p().raw()
                }),
                self.zone(),
            );
            test_data.cast::<SafepointTableTestBiggerTestTestBodyData>().add(1).construct(
                0x21a,
                4,
                0x6c1,
                initializer_list::<i32>::of({
                    t_2 = [13];
                    t_2.p().raw()
                }),
                self.zone(),
            );
            test_data.cast::<SafepointTableTestBiggerTestTestBodyData>().add(2).construct(
                0x2c4,
                5,
                0x6c5,
                initializer_list::<i32>::of({
                    t_3 = [13];
                    t_3.p().raw()
                }),
                self.zone(),
            );
            test_data.cast::<SafepointTableTestBiggerTestTestBodyData>().add(3).construct(
                0x2e5,
                no_deopt,
                no_trampoline,
                initializer_list::<i32>::of({
                    t_4 = [13, 15];
                    t_4.p().raw()
                }),
                self.zone(),
            );
            test_data.cast::<SafepointTableTestBiggerTestTestBodyData>().add(4).construct(
                0x304,
                6,
                0x6c9,
                initializer_list::<i32>::of({
                    t_5 = [13, 14, 15];
                    t_5.p().raw()
                }),
                self.zone(),
            );
            test_data.cast::<SafepointTableTestBiggerTestTestBodyData>().add(5).construct(
                0x325,
                7,
                0x6cd,
                initializer_list::<i32>::of({
                    t_6 = [13];
                    t_6.p().raw()
                }),
                self.zone(),
            );
            test_data.cast::<SafepointTableTestBiggerTestTestBodyData>().add(6).construct(
                0x369,
                8,
                0x6d1,
                initializer_list::<i32>::of({
                    t_7 = [8, 13];
                    t_7.p().raw()
                }),
                self.zone(),
            );
            test_data.cast::<SafepointTableTestBiggerTestTestBodyData>().add(7).construct(
                0x3f8,
                no_deopt,
                no_trampoline,
                initializer_list::<i32>::of({
                    t_8 = [8, 13];
                    t_8.p().raw()
                }),
                self.zone(),
            );
            test_data.cast::<SafepointTableTestBiggerTestTestBodyData>().add(8).construct(
                0x44b,
                no_deopt,
                no_trampoline,
                initializer_list::<i32>::of({
                    t_9 = [8, 13, 15];
                    t_9.p().raw()
                }),
                self.zone(),
            );
            test_data.cast::<SafepointTableTestBiggerTestTestBodyData>().add(9).construct(
                0x468,
                9,
                0x6d5,
                initializer_list::<i32>::of({
                    t_10 = [8, 13];
                    t_10.p().raw()
                }),
                self.zone(),
            );
            test_data.cast::<SafepointTableTestBiggerTestTestBodyData>().add(10).construct(
                0x490,
                10,
                0x6d9,
                initializer_list::<i32>::of({
                    t_11 = [13];
                    t_11.p().raw()
                }),
                self.zone(),
            );
            test_data.cast::<SafepointTableTestBiggerTestTestBodyData>().add(11).construct(
                0x51d,
                no_deopt,
                no_trampoline,
                initializer_list::<i32>::of({
                    t_12 = [13];
                    t_12.p().raw()
                }),
                self.zone(),
            );
            test_data.cast::<SafepointTableTestBiggerTestTestBodyData>().add(12).construct(
                0x585,
                no_deopt,
                no_trampoline,
                initializer_list::<i32>::of({
                    t_13 = [13, 14];
                    t_13.p().raw()
                }),
                self.zone(),
            );
            test_data.cast::<SafepointTableTestBiggerTestTestBodyData>().add(13).construct(
                0x5ba,
                11,
                0x6dd,
                initializer_list::<i32>::of({
                    t_14 = [13];
                    t_14.p().raw()
                }),
                self.zone(),
            );
            test_data.cast::<SafepointTableTestBiggerTestTestBodyData>().add(14).construct(
                0x5df,
                12,
                0x6e1,
                initializer_list::<i32>::of(&[13]),
                self.zone(),
            );
        }
        for data in rt::each_in(test_data) {
            {
                rt::object!(SafepointTableBuilderSafepoint, sp = builder.define_safepoint(assembler, data.pc));
                sp.define_tagged_stack_slots(data.bits.p());
            }
            if data.deopt != no_deopt {
                last_updated = builder.update_deoptimization_info(data.pc, data.trampoline, last_updated, data.deopt);
            }
        }
        builder.emit(assembler, SAFEPOINT_TABLE_TEST_BIGGER_TEST_TEST_BODY_STACK_SLOT_COUNT);
        rt::scoped!(unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>, fake_code = assembler.release_buffer());
        let instruction_start = fake_code.start().raw() as usize;
        let safepoint_table_start = instruction_start.wrapping_add(builder.safepoint_table_offset() as usize);
        // Useful for debugging this test.
        let flip_index = move |original_index: i32| (17i32 - 1).wrapping_sub(original_index);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut flip_index(17 - 1)),
            i32,
            i32,
            c"0",
            c"flip_index(kStackSlotCount - 1)",
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            283
        );
        expect_eq!(
            Ptr::to(&mut (17 - 1)),
            Ptr::to(&mut flip_index(0)),
            i32,
            i32,
            c"kStackSlotCount - 1",
            c"flip_index(0)",
            c"../../test/unittests/codegen/safepoint-table-unittest.cc",
            284
        );
        for data in rt::each_in(test_data) {
            rt::object!(
                gtest_trace = ScopedTrace::construct_i32(
                    c"../../test/unittests/codegen/safepoint-table-unittest.cc".p(),
                    287,
                    data.pc.p()
                )
            );
            rt::object!(mut table = SafepointTable::for_test(instruction_start, safepoint_table_start));
            expect_eq!(
                SAFEPOINT_TABLE_TEST_BIGGER_TEST_TEST_BODY_STACK_SLOT_COUNT_STATIC.p(),
                Ptr::to(&mut table.stack_slots()),
                i32,
                i32,
                c"kStackSlotCount",
                c"table.stack_slots()",
                c"../../test/unittests/codegen/safepoint-table-unittest.cc",
                290
            );
            let entry = table.find_entry(instruction_start.wrapping_add(data.pc as usize));
            expect_eq!(
                Ptr::to(&mut entry.pc()),
                data.pc.p(),
                i32,
                i32,
                c"entry.pc()",
                c"data.pc",
                c"../../test/unittests/codegen/safepoint-table-unittest.cc",
                292
            );
            if data.deopt != no_deopt {
                expect_eq!(
                    Ptr::to(&mut entry.deoptimization_index()),
                    data.deopt.p(),
                    i32,
                    i32,
                    c"entry.deoptimization_index()",
                    c"data.deopt",
                    c"../../test/unittests/codegen/safepoint-table-unittest.cc",
                    294
                );
                expect_eq_2!(
                    Ptr::to(&mut entry.trampoline_pc()),
                    data.trampoline.p(),
                    i32,
                    i32,
                    c"entry.trampoline_pc()",
                    c"data.trampoline",
                    c"../../test/unittests/codegen/safepoint-table-unittest.cc",
                    295
                );
            }
            let begin = data.bits.begin();
            let end = data.bits.end();
            while !begin.eq(end.base.p()) {
                {
                    let bit = begin.deref();
                    rt::object!(
                        gtest_trace_2 = ScopedTrace::construct_i32(
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".p(),
                            298,
                            bit.p()
                        )
                    );
                    expect_true_2!(
                        contains(entry.tagged_slots(), flip_index(bit)),
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc",
                        c"Contains(entry.tagged_slots(), flip_index(bit))",
                        299
                    );
                }
                begin.inc();
            }
        }
        // Test the deduplication logic: when looking for a PC between two safepoints
        // or trampoline, return the preceding safepoint/trampoline.
        let mut fallbacks: [pair<i32, i32>; 8] = [
            /* Right after an existing PC. */ pair::<i32, i32>::with_u1(0xdd, 0xdc),
            /* Right before the next PC. */ pair::<i32, i32>::with_u1(0x2c3, 0x21a),
            /* After the last PC. */ pair::<i32, i32>::with_u1(0x600, 0x5df),
            /* Trampoline. */ pair::<i32, i32>::with_u1(0x6bd, 0xdc),
            /* Between two trampolines. */ pair::<i32, i32>::with_u1(0x6c0, 0xdc),
            /* Next trampoline. */ pair::<i32, i32>::with_u1(0x6c1, 0x21a),
            /* Must rewind past two entries without trampolines. */ pair::<i32, i32>::with_u1(0x6dc, 0x490),
            pair::<i32, i32>::with_u1(0x700, 0x5df),
        ]; // Beyond the last trampoline.
        for at_4 in rt::each_in(fallbacks.p()) {
            let pair { first: lookup, second: returned } = *at_4;
            rt::object!(mut table = SafepointTable::for_test(instruction_start, safepoint_table_start));
            let entry = table.find_entry(instruction_start.wrapping_add(lookup as usize));
            expect_eq_2!(
                Ptr::to(&mut entry.pc()),
                returned.p(),
                i32,
                i32,
                c"entry.pc()",
                c"returned",
                c"../../test/unittests/codegen/safepoint-table-unittest.cc",
                318
            );
        }
    }
}

pub static SAFEPOINT_TABLE_TEST_BIGGER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_safepoint_table_test_bigger_test_test_info() {
    *SAFEPOINT_TABLE_TEST_BIGGER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SafepointTableTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Bigger".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    212,
                ))
                .0,
            ),
            get_type_id_test_with_zone(),
            SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/safepoint-table-unittest.cc".p(),
                212,
            ),
            SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/safepoint-table-unittest.cc".p(),
                212,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSafepointTableTestBiggerTest>(
                    TestFactoryImpl::<SafepointTableTestBiggerTest>::new_safepoint_table_test_bigger_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub const SAFEPOINT_TABLE_TEST_BIGGER_TEST_TEST_BODY_STACK_SLOT_COUNT: i32 = 17;

pub static SAFEPOINT_TABLE_TEST_BIGGER_TEST_TEST_BODY_STACK_SLOT_COUNT_STATIC: rt::Const<i32> =
    rt::Const::new(SAFEPOINT_TABLE_TEST_BIGGER_TEST_TEST_BODY_STACK_SLOT_COUNT);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTestBiggerTestTestBodyData {
    pub pc: i32,
    pub deopt: i32,
    pub trampoline: i32,
    pub bits: GrowableBitVector,
}

impl SafepointTableTestBiggerTestTestBodyData {
    #[inline]
    pub unsafe fn construct(
        &self,
        pc: i32,
        deopt: i32,
        trampoline: i32,
        bit_list: initializer_list<i32>,
        zone: Ptr<Zone>,
    ) {
        self.m().pc = pc;
        self.m().deopt = deopt;
        self.m().trampoline = trampoline;
        self.bits.construct();
        for bit in rt::values(bit_list.begin(), bit_list.end()) {
            self.bits.add(bit, zone);
        }
    }
}

impl SafepointTableTestBiggerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SAFEPOINT_TABLE_TEST_BIGGER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTestBiggerTestVtable {
    pub destroy: unsafe fn(*mut SafepointTableTestBiggerTest),
    pub delete: unsafe fn(*mut SafepointTableTestBiggerTest),
    pub set_up: unsafe fn(*mut SafepointTableTestBiggerTest),
    pub tear_down: unsafe fn(*mut SafepointTableTestBiggerTest),
    pub test_body: unsafe fn(*mut SafepointTableTestBiggerTest),
    pub setup: unsafe fn(*mut SafepointTableTestBiggerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SAFEPOINT_TABLE_TEST_BIGGER_TEST_VTABLE: rt::Const<(rt::VTable<SafepointTableTestBiggerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SafepointTableTestBiggerTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTestDecodeSafepointEntryTest {
    pub base: TestWithZone,
}

rt::derives!(SafepointTableTestDecodeSafepointEntryTest, base: TestWithZone);

impl SafepointTableTestDecodeSafepointEntryTest {
    pub unsafe fn test_body(&self) {
        rt::object!(mut safepoint = UniqueArray::<u8>::make(TEST_BODY_SIZE));
        rt::object!(mut tagged_slots = UniqueArray::<u8>::make(TEST_BODY_SIZE));
        rt::object!(mut expected_vector = UniqueArray::<u8>::make(TEST_BODY_SIZE));
        let safepoint = safepoint.p();
        let expected_vector = expected_vector.p();
        let tagged_slots = tagged_slots.p();
        let test = move |input: initializer_list<u8>, expected: initializer_list<u8>| {
            copy::<_, _, u8>(input.begin(), input.end(), safepoint.data());
            // We could zero out the tail of {safepoint}, but we shouldn't need to:
            // the decoder shouldn't read too far.
            // We can't compare against {expected[i]} directly, so write {expected}
            // into {expected_vector}.
            copy::<_, _, u8>(expected.begin(), expected.end(), expected_vector.data());
            let mut ptr = safepoint.data();
            decode_safepoint_entry_update_tagged_slots(ptr.p(), tagged_slots);
            // DCHECK_EQ(ptr, safepoint.data() + input.size());
            for i in 0..expected.size() {
                expect_eq_2!(
                    tagged_slots.index(i),
                    expected_vector.index(i),
                    u8,
                    u8,
                    c"tagged_slots[i]",
                    c"expected_vector[i]",
                    c"../../test/unittests/codegen/safepoint-table-unittest.cc",
                    339
                );
            }
            // In {update_tagged_slots=false} mode, we consume the same number of
            // bytes, but don't touch the output vector.
            let mut no_update = safepoint.data();
            decode_safepoint_entry_no_update_tagged_slots(no_update.p(), tagged_slots);
            rt::dcheck!(ptr == no_update);
            for i in 0..expected.size() {
                expect_eq_2!(
                    tagged_slots.index(i),
                    expected_vector.index(i),
                    u8,
                    u8,
                    c"tagged_slots[i]",
                    c"expected_vector[i]",
                    c"../../test/unittests/codegen/safepoint-table-unittest.cc",
                    347
                );
            }
        };
        // These tests are not independent! In order to test the updating behavior,
        // the {tagged_slots} vector is passed on from each test to the next.

        // Full encoding, setting three bytes.
        test(
            initializer_list::<u8>::of(&[6, 0b00001111, 0b00111100, 0b11110000]),
            initializer_list::<u8>::of(&[0b00001111, 0b00111100, 0b11110000]),
        );
        // Zero-byte as input means nothing changes.
        test(initializer_list::<u8>::of(&[0]), initializer_list::<u8>::of(&[0b00001111, 0b00111100, 0b11110000]));
        // Compact encoding flipping two bits, no skipped bits.
        test(
            initializer_list::<u8>::of(&[0b0_00011_01]),
            initializer_list::<u8>::of(&[0b00001100, 0b00111100, 0b11110000]),
        );
        // Compact encoding flipping two bits, with 11 skipped bits (encoded as 4).
        test(
            initializer_list::<u8>::of(&[0b0_00100_11, 0b0_00011_01]),
            initializer_list::<u8>::of(&[0b00001100, 0b00100100, 0b11110000]),
        );
        // Flipping the same two bits back, but without skipped bits.
        test(
            initializer_list::<u8>::of(&[0b1_00000_01, 0b1_1000000, 1]),
            initializer_list::<u8>::of(&[0b00001100, 0b00111100, 0b11110000]),
        );
    }
}

pub static SAFEPOINT_TABLE_TEST_DECODE_SAFEPOINT_ENTRY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_safepoint_table_test_decode_safepoint_entry_test_test_info() {
    *SAFEPOINT_TABLE_TEST_DECODE_SAFEPOINT_ENTRY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SafepointTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"DecodeSafepointEntry".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/safepoint-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 322)).0), get_type_id_test_with_zone(), SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(c"../../test/unittests/codegen/safepoint-table-unittest.cc".p(), 322), SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/safepoint-table-unittest.cc".p(), 322), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSafepointTableTestDecodeSafepointEntryTest>(TestFactoryImpl::<SafepointTableTestDecodeSafepointEntryTest>::new_safepoint_table_test_decode_safepoint_entry_test())).0).release().cast())
    };
}

/// Bytes. Enough for this test.
pub const TEST_BODY_SIZE: usize = 16;

impl SafepointTableTestDecodeSafepointEntryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SAFEPOINT_TABLE_TEST_DECODE_SAFEPOINT_ENTRY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTestDecodeSafepointEntryTestVtable {
    pub destroy: unsafe fn(*mut SafepointTableTestDecodeSafepointEntryTest),
    pub delete: unsafe fn(*mut SafepointTableTestDecodeSafepointEntryTest),
    pub set_up: unsafe fn(*mut SafepointTableTestDecodeSafepointEntryTest),
    pub tear_down: unsafe fn(*mut SafepointTableTestDecodeSafepointEntryTest),
    pub test_body: unsafe fn(*mut SafepointTableTestDecodeSafepointEntryTest),
    pub setup: unsafe fn(*mut SafepointTableTestDecodeSafepointEntryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SAFEPOINT_TABLE_TEST_DECODE_SAFEPOINT_ENTRY_TEST_VTABLE: rt::Const<(
    rt::VTable<SafepointTableTestDecodeSafepointEntryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SafepointTableTestDecodeSafepointEntryTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTestEncodeSafepointEntryTest {
    pub base: TestWithZone,
}

rt::derives!(SafepointTableTestEncodeSafepointEntryTest, base: TestWithZone);

impl SafepointTableTestEncodeSafepointEntryTest {
    pub unsafe fn test_body(&self) {
        let test = |stack_slot_count: i32,
                    common_prefix: u32,
                    bits_length: i32,
                    bit_list: initializer_list<i32>,
                    result_bytes: initializer_list<u8>,
                    zone: Ptr<Zone>| {
            rt::object!(
                assembler = Assembler::construct(
                    Ptr::to(&mut AssemblerOptions {
                        record_reloc_info_for_serialization: true,
                        enable_root_relative_access: false,
                        enable_simulator_code: false,
                        isolate_independent_code: false,
                        builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                        use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                        generating_embedded_builtin: false,
                        code_range_base: 0,
                        collect_win64_unwind_info: false,
                        emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                        is_wasm: false
                    }),
                    unique_ptr::new()
                )
            );
            rt::local!(bits = BitVector::construct_with_length(bits_length, zone));
            for bit in rt::values(bit_list.begin(), bit_list.end()) {
                (*bits).add(bit);
            }
            rt::scoped!(vector<u8, allocator<u8>>, result = vector::from_initializer_list(result_bytes));
            encode_safepoint_entry(stack_slot_count, common_prefix, bits, assembler);
            let num_bytes_generated = assembler.pc_offset() as usize;
            rt::scoped!(unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>, output = assembler.release_buffer());
            expect_eq!(
                num_bytes_generated.p(),
                Ptr::to(&mut result.size()),
                usize,
                usize,
                c"num_bytes_generated",
                c"result.size()",
                c"../../test/unittests/codegen/safepoint-table-unittest.cc",
                383
            );
            let mut i: usize = 0;
            while i < result.size() {
                {
                    expect_eq_2!(
                        output.start().add(i),
                        result.index_mut(i),
                        u8,
                        u8,
                        c"output->start()[i]",
                        c"result[i]",
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc",
                        385
                    );
                }
                i += 1;
            }
        };
        // Notation: apostrophes separate payload bits from tag bits.
        // One byte xor mask.
        test(10, 9, 1, initializer_list::<i32>::of(&[0]), initializer_list::<u8>::of(&[5]), self.zone());
        test(10, 8, 1, initializer_list::<i32>::of(&[0]), initializer_list::<u8>::of(&[9]), self.zone());
        test(10, 5, 3, initializer_list::<i32>::of(&[0, 2]), initializer_list::<u8>::of(&[0b0_10100_01]), self.zone());
        // Two bytes xor mask.
        test(
            10,
            0,
            9,
            initializer_list::<i32>::of(&[0, 3, 4, 5, 8]),
            initializer_list::<u8>::of(&[0b1_10010_01, 0b0_0010011]),
            self.zone(),
        );
        // One byte to skip 9 bits (encoded as 2), one byte xor mask.
        test(10, 0, 1, initializer_list::<i32>::of(&[0]), initializer_list::<u8>::of(&[0b0_00010_11, 5]), self.zone());
        // Two bytes to skip 53 bits (encoded as 46), two bytes xor mask.
        test(
            60,
            1,
            6,
            initializer_list::<i32>::of(&[0, 5]),
            initializer_list::<u8>::of(&[0b1_01110_11, 1, 0b1_00001_01, 1]),
            self.zone(),
        );
    }
}

pub static SAFEPOINT_TABLE_TEST_ENCODE_SAFEPOINT_ENTRY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_safepoint_table_test_encode_safepoint_entry_test_test_info() {
    *SAFEPOINT_TABLE_TEST_ENCODE_SAFEPOINT_ENTRY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SafepointTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"EncodeSafepointEntry".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/safepoint-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 367)).0), get_type_id_test_with_zone(), SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(c"../../test/unittests/codegen/safepoint-table-unittest.cc".p(), 367), SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/safepoint-table-unittest.cc".p(), 367), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSafepointTableTestEncodeSafepointEntryTest>(TestFactoryImpl::<SafepointTableTestEncodeSafepointEntryTest>::new_safepoint_table_test_encode_safepoint_entry_test())).0).release().cast())
    };
}

impl SafepointTableTestEncodeSafepointEntryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SAFEPOINT_TABLE_TEST_ENCODE_SAFEPOINT_ENTRY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTestEncodeSafepointEntryTestVtable {
    pub destroy: unsafe fn(*mut SafepointTableTestEncodeSafepointEntryTest),
    pub delete: unsafe fn(*mut SafepointTableTestEncodeSafepointEntryTest),
    pub set_up: unsafe fn(*mut SafepointTableTestEncodeSafepointEntryTest),
    pub tear_down: unsafe fn(*mut SafepointTableTestEncodeSafepointEntryTest),
    pub test_body: unsafe fn(*mut SafepointTableTestEncodeSafepointEntryTest),
    pub setup: unsafe fn(*mut SafepointTableTestEncodeSafepointEntryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SAFEPOINT_TABLE_TEST_ENCODE_SAFEPOINT_ENTRY_TEST_VTABLE: rt::Const<(
    rt::VTable<SafepointTableTestEncodeSafepointEntryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SafepointTableTestEncodeSafepointEntryTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
