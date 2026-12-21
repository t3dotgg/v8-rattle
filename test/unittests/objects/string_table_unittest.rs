// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/string-table-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrStringTableTestHasStringTest,
    UniquePtrStringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest,
    UniquePtrStringTableTestInternalizeLongTwoByteWithOneByteContentTest,
    UniquePtrStringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest,
    UniquePtrStringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest,
    UniquePtrStringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest,
    UniquePtrStringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest,
    UniquePtrStringTableTestInternalizeTwoByteIntegerIndexTest, UniquePtrStringTableTestInternalizeUtf8StringTest,
    allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, AllocationType};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{
    is_internalized_string_heap_object, is_sliced_string_heap_object, is_thin_string_heap_object,
};
use crate::src::objects::name::Name;
use crate::src::objects::string::{InternalizedString, SeqTwoByteString, String, ThinString};
use crate::src::objects::tagged::Tagged;
use crate::src::utils::memcopy::copy_chars_i8_u16;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::InternalTestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestHasStringTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(StringTableTestHasStringTest, base: InternalTestWithIsolate);

impl StringTableTestHasStringTest {
    pub unsafe fn test_body(&self) {
        let foo = <DirectHandle<String>>::from_handle(
            self.factory().new_string_from_static_chars::<4>(Ptr::new(rt::literal(b"foo\0")), AllocationType::Young),
        );
        let foo2 = <DirectHandle<String>>::from_handle(
            self.factory().new_string_from_static_chars::<4>(Ptr::new(rt::literal(b"foo\0")), AllocationType::Young),
        );
        let bar = <DirectHandle<String>>::from_handle(
            self.factory().new_string_from_static_chars::<4>(Ptr::new(rt::literal(b"bar\0")), AllocationType::Young),
        );
        let string_table = self.isolate().string_table();
        // Initially, neither is in the table.
        expect_false!(
            string_table.has_string(self.isolate(), foo),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"string_table->HasString(isolate(), foo)",
            25
        );
        expect_false!(
            string_table.has_string(self.isolate(), foo2),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"string_table->HasString(isolate(), foo2)",
            26
        );
        expect_false!(
            string_table.has_string(self.isolate(), bar),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"string_table->HasString(isolate(), bar)",
            27
        );
        // Internalize 'foo'.
        let foo_internalized = self.factory().internalize_string_direct_handle_string(foo);
        expect_true!(
            is_internalized_string_heap_object(foo_internalized.deref().base),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"IsInternalizedString(*foo_internalized)",
            31
        );
        // Now 'foo' should be in the table, but 'bar' should not.
        expect_true!(
            string_table.has_string(self.isolate(), foo),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"string_table->HasString(isolate(), foo)",
            34
        );
        expect_true!(
            string_table.has_string(self.isolate(), foo2),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"string_table->HasString(isolate(), foo2)",
            35
        );
        expect_false!(
            string_table.has_string(self.isolate(), bar),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"string_table->HasString(isolate(), bar)",
            36
        );
        // Check with the internalized handle itself.
        expect_true!(
            string_table.has_string(self.isolate(), foo_internalized),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"string_table->HasString(isolate(), foo_internalized)",
            39
        );
        // Internalize 'bar'.
        let bar_internalized = self.factory().internalize_string_direct_handle_string(bar);
        expect_true!(
            is_internalized_string_heap_object(bar_internalized.deref().base),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"IsInternalizedString(*bar_internalized)",
            43
        );
        // Both should be in the table now.
        expect_true!(
            string_table.has_string(self.isolate(), foo),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"string_table->HasString(isolate(), foo)",
            46
        );
        expect_true_2!(
            string_table.has_string(self.isolate(), bar),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"string_table->HasString(isolate(), bar)",
            47
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StringTableTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"HasString".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/string-table-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    17,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/string-table-unittest.cc".p(),
                17,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/string-table-unittest.cc".p(),
                17,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStringTableTestHasStringTest>(
                    TestFactoryImpl::<StringTableTestHasStringTest>::new_string_table_test_has_string_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StringTableTestHasStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRING_TABLE_TEST_HAS_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestHasStringTestVtable {
    pub destroy: unsafe fn(*mut StringTableTestHasStringTest),
    pub delete: unsafe fn(*mut StringTableTestHasStringTest),
    pub set_up: unsafe fn(*mut StringTableTestHasStringTest),
    pub tear_down: unsafe fn(*mut StringTableTestHasStringTest),
    pub test_body: unsafe fn(*mut StringTableTestHasStringTest),
    pub setup: unsafe fn(*mut StringTableTestHasStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRING_TABLE_TEST_HAS_STRING_TEST_VTABLE: rt::Const<(rt::VTable<StringTableTestHasStringTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StringTableTestHasStringTestVtable {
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
pub struct StringTableTestInternalizeUtf8StringTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(StringTableTestInternalizeUtf8StringTest, base: InternalTestWithIsolate);

impl StringTableTestInternalizeUtf8StringTest {
    pub unsafe fn test_body(&self) {
        let check_internalized_strings = move |strings: Ptr<Ptr<i8>>| {
            let mut ptr = strings;
            while !(*ptr).is_null() {
                {
                    let string = *ptr;
                    let _scope = rt::scoped(HandleScope::new(self.isolate()));
                    let a = <DirectHandle<String>>::from_handle(
                        self.factory().internalize_utf8_string(string_view::from_value(string)),
                    );
                    expect_true!(
                        is_internalized_string_heap_object(a.deref().base),
                        c"../../test/unittests/objects/string-table-unittest.cc",
                        c"IsInternalizedString(*a)",
                        71
                    );
                    let mut b = <DirectHandle<String>>::from_handle(
                        self.factory().internalize_utf8_string(string_view::from_value(string)),
                    );
                    expect_eq!(
                        Ptr::to(&mut b.deref()),
                        Ptr::to(&mut a.deref()),
                        Tagged<String>,
                        Tagged<String>,
                        c"*b",
                        c"*a",
                        c"../../test/unittests/objects/string-table-unittest.cc",
                        73
                    );
                    expect_true!(
                        b.is_one_byte_equal_to(string_view::from_value(string)),
                        c"../../test/unittests/objects/string-table-unittest.cc",
                        c"b->IsOneByteEqualTo(string)",
                        74
                    );
                    b = <DirectHandle<String>>::from_handle(
                        self.factory().internalize_utf8_string(string_view::from_value(string)),
                    );
                    expect_eq!(
                        Ptr::to(&mut b.deref()),
                        Ptr::to(&mut a.deref()),
                        Tagged<String>,
                        Tagged<String>,
                        c"*b",
                        c"*a",
                        c"../../test/unittests/objects/string-table-unittest.cc",
                        76
                    );
                    expect_true_2!(
                        b.is_one_byte_equal_to(string_view::from_value(string)),
                        c"../../test/unittests/objects/string-table-unittest.cc",
                        c"b->IsOneByteEqualTo(string)",
                        77
                    );
                }
                ptr = ptr.add(1);
            }
        };
        check_internalized_strings(TEST_STRINGS.p().cast());
        // Re-checking lookups of already internalized strings.
        check_internalized_strings(TEST_STRINGS.p().cast());
    }
}

pub static STRING_TABLE_TEST_INTERNALIZE_UTF8_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_string_table_test_internalize_utf8_string_test_test_info() {
    *STRING_TABLE_TEST_INTERNALIZE_UTF8_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"InternalizeUtf8String".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/string-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 50)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".p(), 50), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".p(), 50), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringTableTestInternalizeUtf8StringTest>(TestFactoryImpl::<StringTableTestInternalizeUtf8StringTest>::new_string_table_test_internalize_utf8_string_test())).0).release().cast())
    };
}

pub static TEST_STRINGS: rt::Const<[Ptr<i8>; 60]> = rt::Const::new([
    Ptr::new(c"abstract".as_ptr()),
    Ptr::new(c"boolean".as_ptr()),
    Ptr::new(c"break".as_ptr()),
    Ptr::new(c"byte".as_ptr()),
    Ptr::new(c"case".as_ptr()),
    Ptr::new(c"catch".as_ptr()),
    Ptr::new(c"char".as_ptr()),
    Ptr::new(c"class".as_ptr()),
    Ptr::new(c"const".as_ptr()),
    Ptr::new(c"continue".as_ptr()),
    Ptr::new(c"debugger".as_ptr()),
    Ptr::new(c"default".as_ptr()),
    Ptr::new(c"delete".as_ptr()),
    Ptr::new(c"do".as_ptr()),
    Ptr::new(c"double".as_ptr()),
    Ptr::new(c"else".as_ptr()),
    Ptr::new(c"enum".as_ptr()),
    Ptr::new(c"export".as_ptr()),
    Ptr::new(c"extends".as_ptr()),
    Ptr::new(c"false".as_ptr()),
    Ptr::new(c"final".as_ptr()),
    Ptr::new(c"finally".as_ptr()),
    Ptr::new(c"float".as_ptr()),
    Ptr::new(c"for".as_ptr()),
    Ptr::new(c"function".as_ptr()),
    Ptr::new(c"goto".as_ptr()),
    Ptr::new(c"if".as_ptr()),
    Ptr::new(c"implements".as_ptr()),
    Ptr::new(c"import".as_ptr()),
    Ptr::new(c"in".as_ptr()),
    Ptr::new(c"instanceof".as_ptr()),
    Ptr::new(c"int".as_ptr()),
    Ptr::new(c"interface".as_ptr()),
    Ptr::new(c"long".as_ptr()),
    Ptr::new(c"native".as_ptr()),
    Ptr::new(c"new".as_ptr()),
    Ptr::new(c"null".as_ptr()),
    Ptr::new(c"package".as_ptr()),
    Ptr::new(c"private".as_ptr()),
    Ptr::new(c"protected".as_ptr()),
    Ptr::new(c"public".as_ptr()),
    Ptr::new(c"return".as_ptr()),
    Ptr::new(c"short".as_ptr()),
    Ptr::new(c"static".as_ptr()),
    Ptr::new(c"super".as_ptr()),
    Ptr::new(c"switch".as_ptr()),
    Ptr::new(c"synchronized".as_ptr()),
    Ptr::new(c"this".as_ptr()),
    Ptr::new(c"throw".as_ptr()),
    Ptr::new(c"throws".as_ptr()),
    Ptr::new(c"transient".as_ptr()),
    Ptr::new(c"true".as_ptr()),
    Ptr::new(c"try".as_ptr()),
    Ptr::new(c"typeof".as_ptr()),
    Ptr::new(c"var".as_ptr()),
    Ptr::new(c"void".as_ptr()),
    Ptr::new(c"volatile".as_ptr()),
    Ptr::new(c"while".as_ptr()),
    Ptr::new(c"with".as_ptr()),
    Ptr::null(),
]);

impl StringTableTestInternalizeUtf8StringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRING_TABLE_TEST_INTERNALIZE_UTF8_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizeUtf8StringTestVtable {
    pub destroy: unsafe fn(*mut StringTableTestInternalizeUtf8StringTest),
    pub delete: unsafe fn(*mut StringTableTestInternalizeUtf8StringTest),
    pub set_up: unsafe fn(*mut StringTableTestInternalizeUtf8StringTest),
    pub tear_down: unsafe fn(*mut StringTableTestInternalizeUtf8StringTest),
    pub test_body: unsafe fn(*mut StringTableTestInternalizeUtf8StringTest),
    pub setup: unsafe fn(*mut StringTableTestInternalizeUtf8StringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRING_TABLE_TEST_INTERNALIZE_UTF8_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<StringTableTestInternalizeUtf8StringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringTableTestInternalizeUtf8StringTestVtable {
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

pub unsafe fn new_two_byte_string_from_ascii(
    isolate: Ptr<Isolate>,
    str_: string_view,
    allocation: AllocationType,
) -> DirectHandle<SeqTwoByteString> {
    let length = str_.length() as i32;
    let result = <DirectHandle<SeqTwoByteString>>::from_handle(
        isolate.factory().new_raw_two_byte_string(length as u32, allocation, AllocationHint::new()).to_handle_checked(),
    );
    let no_gc = DisallowGarbageCollection::new();
    copy_chars_i8_u16(result.get_chars(no_gc).raw(), str_.data().raw(), length as usize);
    result
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest, base: InternalTestWithIsolate);

impl StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest {
    pub unsafe fn test_body(&self) {
        let str_ = <DirectHandle<String>>::from_direct_handle_seq_two_byte_string(new_two_byte_string_from_ascii(
            self.isolate(),
            string_view::of(c"prehashed_young_ascii"),
            AllocationType::Young,
        ));
        expect_true!(
            str_.is_two_byte_representation(),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"str->IsTwoByteRepresentation()",
            106
        );
        str_.ensure_hash();
        expect_true!(
            str_.has_hash_code(),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"str->HasHashCode()",
            108
        );
        let internalized = self.factory().internalize_string_direct_handle_string(str_);
        expect_true!(
            is_internalized_string_heap_object(internalized.deref().base),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"IsInternalizedString(*internalized)",
            111
        );
        expect_true_2!(
            internalized.is_one_byte_representation(),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"internalized->IsOneByteRepresentation()",
            112
        );
    }
}

pub static STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_YOUNG_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_string_table_test_internalize_pre_hashed_young_two_byte_with_one_byte_content_test_test_info() {
    *STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_YOUNG_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"InternalizePreHashedYoungTwoByteWithOneByteContent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/string-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 103)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".p(), 103), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".p(), 103), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest>(TestFactoryImpl::<StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest>::new_string_table_test_internalize_pre_hashed_young_two_byte_with_one_byte_content_test())).0).release().cast())
    };
}

impl StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_YOUNG_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTestVtable {
    pub destroy: unsafe fn(*mut StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest),
    pub delete: unsafe fn(*mut StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest),
    pub set_up: unsafe fn(*mut StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest),
    pub tear_down: unsafe fn(*mut StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest),
    pub test_body: unsafe fn(*mut StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest),
    pub setup: unsafe fn(
        *mut StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_YOUNG_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTestVtable {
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
pub struct StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest, base: InternalTestWithIsolate);

impl StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest {
    pub unsafe fn test_body(&self) {
        // Old-generation SeqTwoByteString would be in-place internalizable if not
        // canonicalized to one-byte.
        let str_ = <DirectHandle<String>>::from_direct_handle_seq_two_byte_string(new_two_byte_string_from_ascii(
            self.isolate(),
            string_view::of(c"prehashed_old_ascii"),
            AllocationType::Old,
        ));
        expect_true!(
            str_.is_two_byte_representation(),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"str->IsTwoByteRepresentation()",
            120
        );
        str_.ensure_hash();
        expect_true!(
            str_.has_hash_code(),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"str->HasHashCode()",
            122
        );
        let internalized = self.factory().internalize_string_direct_handle_string(str_);
        expect_true!(
            is_internalized_string_heap_object(internalized.deref().base),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"IsInternalizedString(*internalized)",
            125
        );
        expect_true!(
            internalized.is_one_byte_representation(),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"internalized->IsOneByteRepresentation()",
            126
        );
        expect_true!(
            is_thin_string_heap_object(str_.deref().base),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"IsThinString(*str)",
            127
        );
        expect_eq_2!(
            Ptr::to(&mut cast::<ThinString, String, _, Tagged<ThinString>>(str_.deref()).actual()),
            Ptr::to(&mut internalized.deref()),
            Tagged<InternalizedString>,
            Tagged<String>,
            c"Cast<ThinString>(*str)->actual()",
            c"*internalized",
            c"../../test/unittests/objects/string-table-unittest.cc",
            128
        );
    }
}

pub static STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_OLD_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_string_table_test_internalize_pre_hashed_old_two_byte_with_one_byte_content_test_test_info() {
    *STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_OLD_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"InternalizePreHashedOldTwoByteWithOneByteContent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/string-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 115)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".p(), 115), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".p(), 115), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest>(TestFactoryImpl::<StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest>::new_string_table_test_internalize_pre_hashed_old_two_byte_with_one_byte_content_test())).0).release().cast())
    };
}

impl StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_OLD_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTestVtable {
    pub destroy: unsafe fn(*mut StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest),
    pub delete: unsafe fn(*mut StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest),
    pub set_up: unsafe fn(*mut StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest),
    pub tear_down: unsafe fn(*mut StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest),
    pub test_body: unsafe fn(*mut StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest),
    pub setup: unsafe fn(
        *mut StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_OLD_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTestVtable {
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
pub struct StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest, base: InternalTestWithIsolate);

impl StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest {
    pub unsafe fn test_body(&self) {
        let str_ = <DirectHandle<String>>::from_direct_handle_seq_two_byte_string(new_two_byte_string_from_ascii(
            self.isolate(),
            string_view::of(c"hashed_via_has_string"),
            AllocationType::Young,
        ));
        expect_false!(
            self.isolate().string_table().has_string(self.isolate(), str_),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"isolate()->string_table()->HasString(isolate(), str)",
            134
        );
        expect_true!(
            str_.has_hash_code(),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"str->HasHashCode()",
            135
        );
        let internalized = self.factory().internalize_string_direct_handle_string(str_);
        expect_true!(
            is_internalized_string_heap_object(internalized.deref().base),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"IsInternalizedString(*internalized)",
            138
        );
        expect_true_2!(
            internalized.is_one_byte_representation(),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"internalized->IsOneByteRepresentation()",
            139
        );
    }
}

pub static STRING_TABLE_TEST_INTERNALIZE_HAS_STRING_HASHED_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_string_table_test_internalize_has_string_hashed_two_byte_with_one_byte_content_test_test_info() {
    *STRING_TABLE_TEST_INTERNALIZE_HAS_STRING_HASHED_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"InternalizeHasStringHashedTwoByteWithOneByteContent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/string-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 131)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".p(), 131), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".p(), 131), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest>(TestFactoryImpl::<StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest>::new_string_table_test_internalize_has_string_hashed_two_byte_with_one_byte_content_test())).0).release().cast())
    };
}

impl StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STRING_TABLE_TEST_INTERNALIZE_HAS_STRING_HASHED_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTestVtable {
    pub destroy: unsafe fn(*mut StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest),
    pub delete: unsafe fn(*mut StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest),
    pub set_up: unsafe fn(*mut StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest),
    pub tear_down: unsafe fn(*mut StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest),
    pub test_body: unsafe fn(*mut StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest),
    pub setup: unsafe fn(
        *mut StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRING_TABLE_TEST_INTERNALIZE_HAS_STRING_HASHED_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTestVtable {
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
pub struct StringTableTestInternalizeLongTwoByteWithOneByteContentTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(StringTableTestInternalizeLongTwoByteWithOneByteContentTest, base: InternalTestWithIsolate);

impl StringTableTestInternalizeLongTwoByteWithOneByteContentTest {
    pub unsafe fn test_body(&self) {
        // Strings longer than MAX_HASH_CALC_LENGTH use a trivial hash without scanning
        // content in ensure_raw_hash.
        rt::scoped!(
            string,
            long_ascii =
                string::with_n((String::MAX_HASH_CALC_LENGTH + 10) as usize, b'a' as i8, rt::zeroed!(allocator<i8>))
        );
        let str_ = <DirectHandle<String>>::from_direct_handle_seq_two_byte_string(new_two_byte_string_from_ascii(
            self.isolate(),
            long_ascii.to_basic_string_view(),
            AllocationType::Old,
        ));
        expect_true!(
            str_.is_two_byte_representation(),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"str->IsTwoByteRepresentation()",
            148
        );
        let internalized = self.factory().internalize_string_direct_handle_string(str_);
        expect_true!(
            is_internalized_string_heap_object(internalized.deref().base),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"IsInternalizedString(*internalized)",
            151
        );
        expect_true_2!(
            internalized.is_one_byte_representation(),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"internalized->IsOneByteRepresentation()",
            152
        );
    }
}

pub static STRING_TABLE_TEST_INTERNALIZE_LONG_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_string_table_test_internalize_long_two_byte_with_one_byte_content_test_test_info() {
    *STRING_TABLE_TEST_INTERNALIZE_LONG_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"InternalizeLongTwoByteWithOneByteContent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/string-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 142)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".p(), 142), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".p(), 142), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringTableTestInternalizeLongTwoByteWithOneByteContentTest>(TestFactoryImpl::<StringTableTestInternalizeLongTwoByteWithOneByteContentTest>::new_string_table_test_internalize_long_two_byte_with_one_byte_content_test())).0).release().cast())
    };
}

impl StringTableTestInternalizeLongTwoByteWithOneByteContentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRING_TABLE_TEST_INTERNALIZE_LONG_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizeLongTwoByteWithOneByteContentTestVtable {
    pub destroy: unsafe fn(*mut StringTableTestInternalizeLongTwoByteWithOneByteContentTest),
    pub delete: unsafe fn(*mut StringTableTestInternalizeLongTwoByteWithOneByteContentTest),
    pub set_up: unsafe fn(*mut StringTableTestInternalizeLongTwoByteWithOneByteContentTest),
    pub tear_down: unsafe fn(*mut StringTableTestInternalizeLongTwoByteWithOneByteContentTest),
    pub test_body: unsafe fn(*mut StringTableTestInternalizeLongTwoByteWithOneByteContentTest),
    pub setup: unsafe fn(
        *mut StringTableTestInternalizeLongTwoByteWithOneByteContentTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRING_TABLE_TEST_INTERNALIZE_LONG_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<StringTableTestInternalizeLongTwoByteWithOneByteContentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringTableTestInternalizeLongTwoByteWithOneByteContentTestVtable {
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
pub struct StringTableTestInternalizeTwoByteIntegerIndexTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(StringTableTestInternalizeTwoByteIntegerIndexTest, base: InternalTestWithIsolate);

impl StringTableTestInternalizeTwoByteIntegerIndexTest {
    pub unsafe fn test_body(&self) {
        let unhashed_idx = <DirectHandle<String>>::from_direct_handle_seq_two_byte_string(
            new_two_byte_string_from_ascii(self.isolate(), string_view::of(c"12345"), AllocationType::Old),
        );
        expect_true!(
            unhashed_idx.is_two_byte_representation(),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"unhashed_idx->IsTwoByteRepresentation()",
            158
        );
        let internalized_unhashed = self.factory().internalize_string_direct_handle_string(unhashed_idx);
        expect_true!(
            is_internalized_string_heap_object(internalized_unhashed.deref().base),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"IsInternalizedString(*internalized_unhashed)",
            161
        );
        expect_true!(
            internalized_unhashed.is_one_byte_representation(),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"internalized_unhashed->IsOneByteRepresentation()",
            162
        );
        expect_true!(
            Name::is_integer_index(internalized_unhashed.raw_hash_field()),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"Name::IsIntegerIndex(internalized_unhashed->raw_hash_field())",
            163
        );
        let prehashed_idx = <DirectHandle<String>>::from_direct_handle_seq_two_byte_string(
            new_two_byte_string_from_ascii(self.isolate(), string_view::of(c"67890"), AllocationType::Old),
        );
        expect_true!(
            prehashed_idx.is_two_byte_representation(),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"prehashed_idx->IsTwoByteRepresentation()",
            167
        );
        prehashed_idx.ensure_hash();
        expect_true!(
            Name::is_integer_index(prehashed_idx.raw_hash_field()),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"Name::IsIntegerIndex(prehashed_idx->raw_hash_field())",
            169
        );
        let internalized_prehashed = self.factory().internalize_string_direct_handle_string(prehashed_idx);
        expect_true!(
            is_internalized_string_heap_object(internalized_prehashed.deref().base),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"IsInternalizedString(*internalized_prehashed)",
            172
        );
        expect_true!(
            internalized_prehashed.is_one_byte_representation(),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"internalized_prehashed->IsOneByteRepresentation()",
            173
        );
        expect_true_2!(
            Name::is_integer_index(internalized_prehashed.raw_hash_field()),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"Name::IsIntegerIndex(internalized_prehashed->raw_hash_field())",
            174
        );
    }
}

pub static STRING_TABLE_TEST_INTERNALIZE_TWO_BYTE_INTEGER_INDEX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_string_table_test_internalize_two_byte_integer_index_test_test_info() {
    *STRING_TABLE_TEST_INTERNALIZE_TWO_BYTE_INTEGER_INDEX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"InternalizeTwoByteIntegerIndex".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/string-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 155)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".p(), 155), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".p(), 155), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringTableTestInternalizeTwoByteIntegerIndexTest>(TestFactoryImpl::<StringTableTestInternalizeTwoByteIntegerIndexTest>::new_string_table_test_internalize_two_byte_integer_index_test())).0).release().cast())
    };
}

impl StringTableTestInternalizeTwoByteIntegerIndexTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRING_TABLE_TEST_INTERNALIZE_TWO_BYTE_INTEGER_INDEX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizeTwoByteIntegerIndexTestVtable {
    pub destroy: unsafe fn(*mut StringTableTestInternalizeTwoByteIntegerIndexTest),
    pub delete: unsafe fn(*mut StringTableTestInternalizeTwoByteIntegerIndexTest),
    pub set_up: unsafe fn(*mut StringTableTestInternalizeTwoByteIntegerIndexTest),
    pub tear_down: unsafe fn(*mut StringTableTestInternalizeTwoByteIntegerIndexTest),
    pub test_body: unsafe fn(*mut StringTableTestInternalizeTwoByteIntegerIndexTest),
    pub setup: unsafe fn(*mut StringTableTestInternalizeTwoByteIntegerIndexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRING_TABLE_TEST_INTERNALIZE_TWO_BYTE_INTEGER_INDEX_TEST_VTABLE: rt::Const<(
    rt::VTable<StringTableTestInternalizeTwoByteIntegerIndexTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringTableTestInternalizeTwoByteIntegerIndexTestVtable {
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
pub struct StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest, base: InternalTestWithIsolate);

impl StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest {
    pub unsafe fn test_body(&self) {
        // When parent is internalized to 1-byte, slice->is_one_byte_representation()
        // remains false while slice->get_flat_content().is_one_byte() becomes true.
        let parent = <DirectHandle<String>>::from_direct_handle_seq_two_byte_string(new_two_byte_string_from_ascii(
            self.isolate(),
            string_view::of(c"0123456789abcdefghij0123456789"),
            AllocationType::Old,
        ));
        let slice = <DirectHandle<String>>::from_handle(self.factory().new_proper_sub_string(parent, 1, 25));
        expect_true!(
            is_sliced_string_heap_object(slice.deref().base),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"IsSlicedString(*slice)",
            183
        );
        expect_true!(
            slice.is_two_byte_representation(),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"slice->IsTwoByteRepresentation()",
            184
        );
        slice.ensure_hash();
        let internalized_parent = self.factory().internalize_string_direct_handle_string(parent);
        expect_true!(
            internalized_parent.is_one_byte_representation(),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"internalized_parent->IsOneByteRepresentation()",
            189
        );
        expect_false!(
            slice.is_one_byte_representation(),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"slice->IsOneByteRepresentation()",
            190
        );
        let internalized_slice = self.factory().internalize_string_direct_handle_string(slice);
        expect_true!(
            is_internalized_string_heap_object(internalized_slice.deref().base),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"IsInternalizedString(*internalized_slice)",
            193
        );
        expect_true_2!(
            internalized_slice.is_one_byte_representation(),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"internalized_slice->IsOneByteRepresentation()",
            194
        );
    }
}

pub static STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_SLICED_TWO_BYTE_WITH_ONE_BYTE_PARENT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_string_table_test_internalize_pre_hashed_sliced_two_byte_with_one_byte_parent_test_test_info() {
    *STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_SLICED_TWO_BYTE_WITH_ONE_BYTE_PARENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"InternalizePreHashedSlicedTwoByteWithOneByteParent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/string-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 177)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".p(), 177), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".p(), 177), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest>(TestFactoryImpl::<StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest>::new_string_table_test_internalize_pre_hashed_sliced_two_byte_with_one_byte_parent_test())).0).release().cast())
    };
}

impl StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_SLICED_TWO_BYTE_WITH_ONE_BYTE_PARENT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTestVtable {
    pub destroy: unsafe fn(*mut StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest),
    pub delete: unsafe fn(*mut StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest),
    pub set_up: unsafe fn(*mut StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest),
    pub tear_down: unsafe fn(*mut StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest),
    pub test_body: unsafe fn(*mut StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest),
    pub setup: unsafe fn(
        *mut StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_SLICED_TWO_BYTE_WITH_ONE_BYTE_PARENT_TEST_VTABLE: rt::Const<(
    rt::VTable<StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTestVtable {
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
pub struct StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest, base: InternalTestWithIsolate);

impl StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest {
    pub unsafe fn test_body(&self) {
        let str_ = <DirectHandle<SeqTwoByteString>>::from_handle(
            self.factory().new_raw_two_byte_string(4, AllocationType::Old, AllocationHint::new()).to_handle_checked(),
        );
        let no_gc = DisallowGarbageCollection::new();
        let chars = str_.get_chars(no_gc);
        *chars.add(0).m() = b'a' as u16;
        *chars.add(1).m() = 0x1234;
        *chars.add(2).m() = b'b' as u16;
        *chars.add(3).m() = b'c' as u16;
        str_.ensure_hash();
        let internalized = self.factory().internalize_string_direct_handle_seq_two_byte_string(str_);
        expect_true!(
            is_internalized_string_heap_object(internalized.deref().base),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"IsInternalizedString(*internalized)",
            211
        );
        expect_true_2!(
            internalized.is_two_byte_representation(),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"internalized->IsTwoByteRepresentation()",
            212
        );
    }
}

pub static STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_TWO_BYTE_WITH_TWO_BYTE_CONTENT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_string_table_test_internalize_pre_hashed_two_byte_with_two_byte_content_test_test_info() {
    *STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_TWO_BYTE_WITH_TWO_BYTE_CONTENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"InternalizePreHashedTwoByteWithTwoByteContent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/string-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 197)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".p(), 197), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".p(), 197), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest>(TestFactoryImpl::<StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest>::new_string_table_test_internalize_pre_hashed_two_byte_with_two_byte_content_test())).0).release().cast())
    };
}

impl StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_TWO_BYTE_WITH_TWO_BYTE_CONTENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTestVtable {
    pub destroy: unsafe fn(*mut StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest),
    pub delete: unsafe fn(*mut StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest),
    pub set_up: unsafe fn(*mut StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest),
    pub tear_down: unsafe fn(*mut StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest),
    pub test_body: unsafe fn(*mut StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest),
    pub setup: unsafe fn(
        *mut StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_TWO_BYTE_WITH_TWO_BYTE_CONTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTestVtable {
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
