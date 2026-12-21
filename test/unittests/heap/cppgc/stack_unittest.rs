// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/stack-unittest.cc

use std::ptr;
use crate::imports::{
    asm_mov_05cd3ef5, asm_mov_12975e80, asm_mov_2d9b15e6, asm_mov_5f955880, asm_mov_d9bd898f, asm_mov_mov_mov_09ad0832,
    asm_mov_mov_mov_35af0126, asm_mov_mov_mov_4f470f1a, asm_mov_mov_mov_70ffdb17, asm_mov_mov_mov_ea938657,
};
use crate::lib::memory::{
    UniquePtrGCStackTestIsOnStackForHeapValueTest, UniquePtrGCStackTestIsOnStackForStackValueTest,
    UniquePtrGCStackTestIteratePointersFindsCalleeSavedRegistersTest,
    UniquePtrGCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest,
    UniquePtrGCStackTestIteratePointersFindsOnStackValueTest,
    UniquePtrGCStackTestIteratePointersFindsParameterNesting0Test,
    UniquePtrGCStackTestIteratePointersFindsParameterNesting1Test,
    UniquePtrGCStackTestIteratePointersFindsParameterNesting2Test,
    UniquePtrGCStackTestIteratePointersFindsParameterNesting3Test,
    UniquePtrGCStackTestIteratePointersFindsParameterNesting4Test,
    UniquePtrGCStackTestIteratePointersFindsParameterNesting5Test,
    UniquePtrGCStackTestIteratePointersFindsParameterNesting6Test,
    UniquePtrGCStackTestIteratePointersFindsParameterNesting7Test,
    UniquePtrGCStackTestIteratePointersFindsParameterNesting8Test, UniquePtrGCStackTestStackAlignmentTest, allocator,
    default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::unreachable;
use crate::src::base::platform::platform;
use crate::src::copies::lib::memory::make_unique_stack;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::heap::base::stack::{Stack, StackVisitor};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_gc_stack_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_false_2, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest {
    pub base: Test,
    pub stack: unique_ptr<Stack, default_delete<Stack>>,
}

rt::derives!(GCStackTest, base: Test);

impl GCStackTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(GC_STACK_TEST_VTABLE));
        self.stack.destroy::<(), (), (), ()>();
        Test::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GC_STACK_TEST_VTABLE));
        self.m().stack = make_unique_stack();
        self.stack.set_stack_start(platform::Stack::get_stack_start().to_void_ptr(), /* check_for_tls= */ true);
    }

    #[inline]
    pub unsafe fn get_stack(&self) -> Ptr<Stack> { self.stack.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestVtable {
    pub destroy: unsafe fn(*mut GCStackTest),
    pub delete: unsafe fn(*mut GCStackTest),
    pub set_up: unsafe fn(*mut GCStackTest),
    pub tear_down: unsafe fn(*mut GCStackTest),
    pub test_body: unsafe fn(*mut GCStackTest),
    pub setup: unsafe fn(*mut GCStackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_VTABLE: rt::Const<(rt::VTable<GCStackTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCStackTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIsOnStackForStackValueTest {
    pub base: GCStackTest,
}

rt::derives!(GCStackTestIsOnStackForStackValueTest, base: GCStackTest);

impl GCStackTestIsOnStackForStackValueTest {
    pub unsafe fn test_body(&self) {
        let mut dummy = Ptr::<rt::c_void>::null();
        expect_true_2!(
            Stack::is_on_stack(dummy.p().cast()),
            c"../../test/unittests/heap/cppgc/stack-unittest.cc",
            c"GetStack()->IsOnStack(&dummy)",
            43
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCStackTest".p(), rt::zeroed!(allocator<i8>))).0), c"IsOnStackForStackValue".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 41)).0), get_type_id_gc_stack_test(), SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 41), SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 41), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCStackTestIsOnStackForStackValueTest>(TestFactoryImpl::<GCStackTestIsOnStackForStackValueTest>::new_gc_stack_test_is_on_stack_for_stack_value_test())).0).release().cast())
    };
}

impl GCStackTestIsOnStackForStackValueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCStackTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GC_STACK_TEST_IS_ON_STACK_FOR_STACK_VALUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCStackTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIsOnStackForStackValueTestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIsOnStackForStackValueTest),
    pub delete: unsafe fn(*mut GCStackTestIsOnStackForStackValueTest),
    pub set_up: unsafe fn(*mut GCStackTestIsOnStackForStackValueTest),
    pub tear_down: unsafe fn(*mut GCStackTestIsOnStackForStackValueTest),
    pub test_body: unsafe fn(*mut GCStackTestIsOnStackForStackValueTest),
    pub setup: unsafe fn(*mut GCStackTestIsOnStackForStackValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_IS_ON_STACK_FOR_STACK_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIsOnStackForStackValueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCStackTestIsOnStackForStackValueTestVtable {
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
pub struct GCStackTestIsOnStackForHeapValueTest {
    pub base: GCStackTest,
}

rt::derives!(GCStackTestIsOnStackForHeapValueTest, base: GCStackTest);

impl GCStackTestIsOnStackForHeapValueTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<i32, default_delete<i32>>, dummy = make_unique::<_, unique_ptr<i32, default_delete<i32>>>(0));
        expect_false_2!(
            Stack::is_on_stack(dummy.get().cast()),
            c"../../test/unittests/heap/cppgc/stack-unittest.cc",
            c"GetStack()->IsOnStack(dummy.get())",
            49
        );
    }
}

pub static GC_STACK_TEST_IS_ON_STACK_FOR_HEAP_VALUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_is_on_stack_for_heap_value_test_test_info() {
    *GC_STACK_TEST_IS_ON_STACK_FOR_HEAP_VALUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCStackTest".p(), rt::zeroed!(allocator<i8>))).0), c"IsOnStackForHeapValue".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 47)).0), get_type_id_gc_stack_test(), SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 47), SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 47), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCStackTestIsOnStackForHeapValueTest>(TestFactoryImpl::<GCStackTestIsOnStackForHeapValueTest>::new_gc_stack_test_is_on_stack_for_heap_value_test())).0).release().cast())
    };
}

impl GCStackTestIsOnStackForHeapValueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCStackTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GC_STACK_TEST_IS_ON_STACK_FOR_HEAP_VALUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCStackTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIsOnStackForHeapValueTestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIsOnStackForHeapValueTest),
    pub delete: unsafe fn(*mut GCStackTestIsOnStackForHeapValueTest),
    pub set_up: unsafe fn(*mut GCStackTestIsOnStackForHeapValueTest),
    pub tear_down: unsafe fn(*mut GCStackTestIsOnStackForHeapValueTest),
    pub test_body: unsafe fn(*mut GCStackTestIsOnStackForHeapValueTest),
    pub setup: unsafe fn(*mut GCStackTestIsOnStackForHeapValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_IS_ON_STACK_FOR_HEAP_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIsOnStackForHeapValueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCStackTestIsOnStackForHeapValueTestVtable {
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
pub struct StackScanner {
    pub base: StackVisitor,
    pub container: unique_ptr<StackScannerContainer, default_delete<StackScannerContainer>>,
    pub found: bool,
}

rt::derives!(StackScanner, base: StackVisitor);

impl StackScanner {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<StackScannerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.container.destroy::<(), (), (), ()>();
        StackVisitor::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackScannerContainer {
    pub value: unique_ptr<i32, default_delete<i32>>,
}

impl StackScannerContainer {
    #[inline]
    pub unsafe fn destroy(&self) { self.value.destroy_2(); }
}

impl StackScanner {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: StackVisitor::new(),
            container: unique_ptr::with_ptr(rt::new_at(
                rt::operator_new(size_of::<StackScannerContainer>()).cast::<StackScannerContainer>(),
                StackScannerContainer { value: unique_ptr::new() },
            )),
            found: false,
        };
        this.vptr = Ptr::new(rt::table!(STACK_SCANNER_VTABLE));
        this.container.value.assign_move_unique_ptr_move(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<i32, default_delete<i32>>>(0)).0,
        ));
        this
    }

    #[inline]
    pub unsafe fn visit_pointer(&self, address: Ptr<rt::c_void>) {
        if address == self.container.value.get().cast() {
            self.m().found = true;
        }
    }

    #[inline]
    pub unsafe fn reset(&self) { self.m().found = false; }

    #[inline]
    pub unsafe fn found(&self) -> bool { self.found }

    #[inline]
    pub unsafe fn needle(&self) -> Ptr<i32> { self.container.value.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackScannerVtable {
    pub destroy: unsafe fn(*mut StackScanner),
    pub delete: unsafe fn(*mut StackScanner),
    pub visit_pointer: unsafe fn(*mut StackScanner, *const rt::c_void),
}

pub static STACK_SCANNER_VTABLE: rt::Const<(rt::VTable<StackScannerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StackScannerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_pointer: |p0, p1| unsafe { (*p0).visit_pointer(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsOnStackValueTest {
    pub base: GCStackTest,
}

rt::derives!(GCStackTestIteratePointersFindsOnStackValueTest, base: GCStackTest);

impl GCStackTestIteratePointersFindsOnStackValueTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<StackScanner, default_delete<StackScanner>>, scanner = make_unique::<_, unique_ptr<StackScanner, default_delete<StackScanner>>>(StackScanner::new()));
        // No check that the needle is initially not found as on some platforms it
        // may be part of  temporaries after setting it up through StackScanner.
        let mut tmp: Ptr<i32> = Ptr::null();
        rt::store_volatile(tmp.p(), scanner.needle());
        self.get_stack().iterate_pointers_for_testing(scanner.get().cast());
        expect_true_2!(scanner.found(), c"../../test/unittests/heap/cppgc/stack-unittest.cc", c"scanner->found()", 88);
    }
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_ON_STACK_VALUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_iterate_pointers_finds_on_stack_value_test_test_info() {
    *GC_STACK_TEST_ITERATE_POINTERS_FINDS_ON_STACK_VALUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCStackTest".p(), rt::zeroed!(allocator<i8>))).0), c"IteratePointersFindsOnStackValue".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 79)).0), get_type_id_gc_stack_test(), SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 79), SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 79), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCStackTestIteratePointersFindsOnStackValueTest>(TestFactoryImpl::<GCStackTestIteratePointersFindsOnStackValueTest>::new_gc_stack_test_iterate_pointers_finds_on_stack_value_test())).0).release().cast())
    };
}

impl GCStackTestIteratePointersFindsOnStackValueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCStackTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GC_STACK_TEST_ITERATE_POINTERS_FINDS_ON_STACK_VALUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCStackTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsOnStackValueTestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIteratePointersFindsOnStackValueTest),
    pub delete: unsafe fn(*mut GCStackTestIteratePointersFindsOnStackValueTest),
    pub set_up: unsafe fn(*mut GCStackTestIteratePointersFindsOnStackValueTest),
    pub tear_down: unsafe fn(*mut GCStackTestIteratePointersFindsOnStackValueTest),
    pub test_body: unsafe fn(*mut GCStackTestIteratePointersFindsOnStackValueTest),
    pub setup: unsafe fn(*mut GCStackTestIteratePointersFindsOnStackValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_ON_STACK_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIteratePointersFindsOnStackValueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCStackTestIteratePointersFindsOnStackValueTestVtable {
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
pub struct GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest {
    pub base: GCStackTest,
}

rt::derives!(GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest, base: GCStackTest);

impl GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<StackScanner, default_delete<StackScanner>>, scanner = make_unique::<_, unique_ptr<StackScanner, default_delete<StackScanner>>>(StackScanner::new()));
        // No check that the needle is initially not found as on some platforms it
        // may be part of  temporaries after setting it up through StackScanner.
        let mut tmp: Ptr<i32> = Ptr::null();
        rt::store_volatile(tmp.p(), scanner.needle());
        self.get_stack().iterate_pointers_for_testing(scanner.get().cast());
        expect_true_2!(scanner.found(), c"../../test/unittests/heap/cppgc/stack-unittest.cc", c"scanner->found()", 103);
    }
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_ON_STACK_VALUE_POTENTIALLY_UNALIGNED_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_iterate_pointers_finds_on_stack_value_potentially_unaligned_test_test_info() {
    *GC_STACK_TEST_ITERATE_POINTERS_FINDS_ON_STACK_VALUE_POTENTIALLY_UNALIGNED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCStackTest".p(), rt::zeroed!(allocator<i8>))).0), c"IteratePointersFindsOnStackValuePotentiallyUnaligned".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 92)).0), get_type_id_gc_stack_test(), SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 92), SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 92), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest>(TestFactoryImpl::<GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest>::new_gc_stack_test_iterate_pointers_finds_on_stack_value_potentially_unaligned_test())).0).release().cast())
    };
}

impl GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCStackTest::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(GC_STACK_TEST_ITERATE_POINTERS_FINDS_ON_STACK_VALUE_POTENTIALLY_UNALIGNED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCStackTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest),
    pub delete: unsafe fn(*mut GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest),
    pub set_up: unsafe fn(*mut GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest),
    pub tear_down: unsafe fn(*mut GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest),
    pub test_body: unsafe fn(*mut GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest),
    pub setup: unsafe fn(
        *mut GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_ON_STACK_VALUE_POTENTIALLY_UNALIGNED_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTestVtable {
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

/// Prevent inlining as that would allow the compiler to prove that the parameter
/// must not actually be materialized.
///
/// Parameter positions are explicit to test various calling conventions.
#[inline(never)]
pub unsafe fn recursively_pass_on_parameter_impl(
    p1: Ptr<rt::c_void>,
    p2: Ptr<rt::c_void>,
    p3: Ptr<rt::c_void>,
    p4: Ptr<rt::c_void>,
    p5: Ptr<rt::c_void>,
    p6: Ptr<rt::c_void>,
    p7: Ptr<rt::c_void>,
    p8: Ptr<rt::c_void>,
    stack: Ptr<Stack>,
    visitor: Ptr<StackVisitor>,
) -> Ptr<rt::c_void> {
    if !p1.is_null() {
        return recursively_pass_on_parameter_impl(
            Ptr::null(),
            p1,
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            stack,
            visitor,
        );
    } else if !p2.is_null() {
        return recursively_pass_on_parameter_impl(
            Ptr::null(),
            Ptr::null(),
            p2,
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            stack,
            visitor,
        );
    } else if !p3.is_null() {
        return recursively_pass_on_parameter_impl(
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            p3,
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            stack,
            visitor,
        );
    } else if !p4.is_null() {
        return recursively_pass_on_parameter_impl(
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            p4,
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            stack,
            visitor,
        );
    } else if !p5.is_null() {
        return recursively_pass_on_parameter_impl(
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            p5,
            Ptr::null(),
            Ptr::null(),
            stack,
            visitor,
        );
    } else if !p6.is_null() {
        return recursively_pass_on_parameter_impl(
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            p6,
            Ptr::null(),
            stack,
            visitor,
        );
    } else if !p7.is_null() {
        return recursively_pass_on_parameter_impl(
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            p7,
            stack,
            visitor,
        );
    } else if !p8.is_null() {
        stack.iterate_pointers_for_testing(visitor);
        return p8;
    }
    Ptr::null()
}

#[inline(never)]
pub unsafe fn recursively_pass_on_parameter(
    num: usize,
    parameter: Ptr<rt::c_void>,
    stack: Ptr<Stack>,
    visitor: Ptr<StackVisitor>,
) -> Ptr<rt::c_void> {
    match num {
        0 => {
            stack.iterate_pointers_for_testing(visitor);
            parameter
        }
        1 => recursively_pass_on_parameter_impl(
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            parameter,
            stack,
            visitor,
        ),
        2 => recursively_pass_on_parameter_impl(
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            parameter,
            Ptr::null(),
            stack,
            visitor,
        ),
        3 => recursively_pass_on_parameter_impl(
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            parameter,
            Ptr::null(),
            Ptr::null(),
            stack,
            visitor,
        ),
        4 => recursively_pass_on_parameter_impl(
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            parameter,
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            stack,
            visitor,
        ),
        5 => recursively_pass_on_parameter_impl(
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            parameter,
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            stack,
            visitor,
        ),
        6 => recursively_pass_on_parameter_impl(
            Ptr::null(),
            Ptr::null(),
            parameter,
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            stack,
            visitor,
        ),
        7 => recursively_pass_on_parameter_impl(
            Ptr::null(),
            parameter,
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            stack,
            visitor,
        ),
        8 => recursively_pass_on_parameter_impl(
            parameter,
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            stack,
            visitor,
        ),
        _ => unreachable!(),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting0Test {
    pub base: GCStackTest,
}

rt::derives!(GCStackTestIteratePointersFindsParameterNesting0Test, base: GCStackTest);

impl GCStackTestIteratePointersFindsParameterNesting0Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<StackScanner, default_delete<StackScanner>>, scanner = make_unique::<_, unique_ptr<StackScanner, default_delete<StackScanner>>>(StackScanner::new()));
        let needle = recursively_pass_on_parameter(0, scanner.needle().cast(), self.get_stack(), scanner.get().cast());
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_void::<i32>(c"scanner->needle()".p(), c"needle".p(), Ptr::to(&mut scanner.needle()), needle.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(),
                        204,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_true_2!(scanner.found(), c"../../test/unittests/heap/cppgc/stack-unittest.cc", c"scanner->found()", 205);
    }
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING0_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_iterate_pointers_finds_parameter_nesting0_test_test_info() {
    *GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCStackTest".p(), rt::zeroed!(allocator<i8>))).0), c"IteratePointersFindsParameterNesting0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 200)).0), get_type_id_gc_stack_test(), SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 200), SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 200), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCStackTestIteratePointersFindsParameterNesting0Test>(TestFactoryImpl::<GCStackTestIteratePointersFindsParameterNesting0Test>::new_gc_stack_test_iterate_pointers_finds_parameter_nesting0_test())).0).release().cast())
    };
}

impl GCStackTestIteratePointersFindsParameterNesting0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        GCStackTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCStackTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting0TestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting0Test),
    pub delete: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting0Test),
    pub set_up: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting0Test),
    pub tear_down: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting0Test),
    pub test_body: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting0Test),
    pub setup:
        unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting0Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING0_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIteratePointersFindsParameterNesting0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCStackTestIteratePointersFindsParameterNesting0TestVtable {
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
pub struct GCStackTestIteratePointersFindsParameterNesting1Test {
    pub base: GCStackTest,
}

rt::derives!(GCStackTestIteratePointersFindsParameterNesting1Test, base: GCStackTest);

impl GCStackTestIteratePointersFindsParameterNesting1Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<StackScanner, default_delete<StackScanner>>, scanner = make_unique::<_, unique_ptr<StackScanner, default_delete<StackScanner>>>(StackScanner::new()));
        let needle = recursively_pass_on_parameter(1, scanner.needle().cast(), self.get_stack(), scanner.get().cast());
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_void::<i32>(c"scanner->needle()".p(), c"needle".p(), Ptr::to(&mut scanner.needle()), needle.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(),
                        212,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_true_2!(scanner.found(), c"../../test/unittests/heap/cppgc/stack-unittest.cc", c"scanner->found()", 213);
    }
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_iterate_pointers_finds_parameter_nesting1_test_test_info() {
    *GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCStackTest".p(), rt::zeroed!(allocator<i8>))).0), c"IteratePointersFindsParameterNesting1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 208)).0), get_type_id_gc_stack_test(), SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 208), SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 208), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCStackTestIteratePointersFindsParameterNesting1Test>(TestFactoryImpl::<GCStackTestIteratePointersFindsParameterNesting1Test>::new_gc_stack_test_iterate_pointers_finds_parameter_nesting1_test())).0).release().cast())
    };
}

impl GCStackTestIteratePointersFindsParameterNesting1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        GCStackTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCStackTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting1TestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting1Test),
    pub delete: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting1Test),
    pub set_up: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting1Test),
    pub tear_down: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting1Test),
    pub test_body: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting1Test),
    pub setup:
        unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING1_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIteratePointersFindsParameterNesting1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCStackTestIteratePointersFindsParameterNesting1TestVtable {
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
pub struct GCStackTestIteratePointersFindsParameterNesting2Test {
    pub base: GCStackTest,
}

rt::derives!(GCStackTestIteratePointersFindsParameterNesting2Test, base: GCStackTest);

impl GCStackTestIteratePointersFindsParameterNesting2Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<StackScanner, default_delete<StackScanner>>, scanner = make_unique::<_, unique_ptr<StackScanner, default_delete<StackScanner>>>(StackScanner::new()));
        let needle = recursively_pass_on_parameter(2, scanner.needle().cast(), self.get_stack(), scanner.get().cast());
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_void::<i32>(c"scanner->needle()".p(), c"needle".p(), Ptr::to(&mut scanner.needle()), needle.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(),
                        220,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_true_2!(scanner.found(), c"../../test/unittests/heap/cppgc/stack-unittest.cc", c"scanner->found()", 221);
    }
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_iterate_pointers_finds_parameter_nesting2_test_test_info() {
    *GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCStackTest".p(), rt::zeroed!(allocator<i8>))).0), c"IteratePointersFindsParameterNesting2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 216)).0), get_type_id_gc_stack_test(), SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 216), SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 216), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCStackTestIteratePointersFindsParameterNesting2Test>(TestFactoryImpl::<GCStackTestIteratePointersFindsParameterNesting2Test>::new_gc_stack_test_iterate_pointers_finds_parameter_nesting2_test())).0).release().cast())
    };
}

impl GCStackTestIteratePointersFindsParameterNesting2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        GCStackTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCStackTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting2TestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting2Test),
    pub delete: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting2Test),
    pub set_up: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting2Test),
    pub tear_down: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting2Test),
    pub test_body: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting2Test),
    pub setup:
        unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING2_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIteratePointersFindsParameterNesting2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCStackTestIteratePointersFindsParameterNesting2TestVtable {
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
pub struct GCStackTestIteratePointersFindsParameterNesting3Test {
    pub base: GCStackTest,
}

rt::derives!(GCStackTestIteratePointersFindsParameterNesting3Test, base: GCStackTest);

impl GCStackTestIteratePointersFindsParameterNesting3Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<StackScanner, default_delete<StackScanner>>, scanner = make_unique::<_, unique_ptr<StackScanner, default_delete<StackScanner>>>(StackScanner::new()));
        let needle = recursively_pass_on_parameter(3, scanner.needle().cast(), self.get_stack(), scanner.get().cast());
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_void::<i32>(c"scanner->needle()".p(), c"needle".p(), Ptr::to(&mut scanner.needle()), needle.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(),
                        228,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_true_2!(scanner.found(), c"../../test/unittests/heap/cppgc/stack-unittest.cc", c"scanner->found()", 229);
    }
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_iterate_pointers_finds_parameter_nesting3_test_test_info() {
    *GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCStackTest".p(), rt::zeroed!(allocator<i8>))).0), c"IteratePointersFindsParameterNesting3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 224)).0), get_type_id_gc_stack_test(), SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 224), SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 224), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCStackTestIteratePointersFindsParameterNesting3Test>(TestFactoryImpl::<GCStackTestIteratePointersFindsParameterNesting3Test>::new_gc_stack_test_iterate_pointers_finds_parameter_nesting3_test())).0).release().cast())
    };
}

impl GCStackTestIteratePointersFindsParameterNesting3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        GCStackTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCStackTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting3TestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting3Test),
    pub delete: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting3Test),
    pub set_up: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting3Test),
    pub tear_down: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting3Test),
    pub test_body: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting3Test),
    pub setup:
        unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING3_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIteratePointersFindsParameterNesting3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCStackTestIteratePointersFindsParameterNesting3TestVtable {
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
pub struct GCStackTestIteratePointersFindsParameterNesting4Test {
    pub base: GCStackTest,
}

rt::derives!(GCStackTestIteratePointersFindsParameterNesting4Test, base: GCStackTest);

impl GCStackTestIteratePointersFindsParameterNesting4Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<StackScanner, default_delete<StackScanner>>, scanner = make_unique::<_, unique_ptr<StackScanner, default_delete<StackScanner>>>(StackScanner::new()));
        let needle = recursively_pass_on_parameter(4, scanner.needle().cast(), self.get_stack(), scanner.get().cast());
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_void::<i32>(c"scanner->needle()".p(), c"needle".p(), Ptr::to(&mut scanner.needle()), needle.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(),
                        236,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_true_2!(scanner.found(), c"../../test/unittests/heap/cppgc/stack-unittest.cc", c"scanner->found()", 237);
    }
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING4_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_iterate_pointers_finds_parameter_nesting4_test_test_info() {
    *GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING4_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCStackTest".p(), rt::zeroed!(allocator<i8>))).0), c"IteratePointersFindsParameterNesting4".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 232)).0), get_type_id_gc_stack_test(), SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 232), SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 232), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCStackTestIteratePointersFindsParameterNesting4Test>(TestFactoryImpl::<GCStackTestIteratePointersFindsParameterNesting4Test>::new_gc_stack_test_iterate_pointers_finds_parameter_nesting4_test())).0).release().cast())
    };
}

impl GCStackTestIteratePointersFindsParameterNesting4Test {
    #[inline]
    pub unsafe fn construct(&self) {
        GCStackTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING4_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCStackTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting4TestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting4Test),
    pub delete: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting4Test),
    pub set_up: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting4Test),
    pub tear_down: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting4Test),
    pub test_body: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting4Test),
    pub setup:
        unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting4Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING4_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIteratePointersFindsParameterNesting4TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCStackTestIteratePointersFindsParameterNesting4TestVtable {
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
pub struct GCStackTestIteratePointersFindsParameterNesting5Test {
    pub base: GCStackTest,
}

rt::derives!(GCStackTestIteratePointersFindsParameterNesting5Test, base: GCStackTest);

impl GCStackTestIteratePointersFindsParameterNesting5Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<StackScanner, default_delete<StackScanner>>, scanner = make_unique::<_, unique_ptr<StackScanner, default_delete<StackScanner>>>(StackScanner::new()));
        let needle = recursively_pass_on_parameter(5, scanner.needle().cast(), self.get_stack(), scanner.get().cast());
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_void::<i32>(c"scanner->needle()".p(), c"needle".p(), Ptr::to(&mut scanner.needle()), needle.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(),
                        244,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_true_2!(scanner.found(), c"../../test/unittests/heap/cppgc/stack-unittest.cc", c"scanner->found()", 245);
    }
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING5_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_iterate_pointers_finds_parameter_nesting5_test_test_info() {
    *GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING5_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCStackTest".p(), rt::zeroed!(allocator<i8>))).0), c"IteratePointersFindsParameterNesting5".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 240)).0), get_type_id_gc_stack_test(), SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 240), SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 240), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCStackTestIteratePointersFindsParameterNesting5Test>(TestFactoryImpl::<GCStackTestIteratePointersFindsParameterNesting5Test>::new_gc_stack_test_iterate_pointers_finds_parameter_nesting5_test())).0).release().cast())
    };
}

impl GCStackTestIteratePointersFindsParameterNesting5Test {
    #[inline]
    pub unsafe fn construct(&self) {
        GCStackTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING5_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCStackTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting5TestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting5Test),
    pub delete: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting5Test),
    pub set_up: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting5Test),
    pub tear_down: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting5Test),
    pub test_body: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting5Test),
    pub setup:
        unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting5Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING5_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIteratePointersFindsParameterNesting5TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCStackTestIteratePointersFindsParameterNesting5TestVtable {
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
pub struct GCStackTestIteratePointersFindsParameterNesting6Test {
    pub base: GCStackTest,
}

rt::derives!(GCStackTestIteratePointersFindsParameterNesting6Test, base: GCStackTest);

impl GCStackTestIteratePointersFindsParameterNesting6Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<StackScanner, default_delete<StackScanner>>, scanner = make_unique::<_, unique_ptr<StackScanner, default_delete<StackScanner>>>(StackScanner::new()));
        let needle = recursively_pass_on_parameter(6, scanner.needle().cast(), self.get_stack(), scanner.get().cast());
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_void::<i32>(c"scanner->needle()".p(), c"needle".p(), Ptr::to(&mut scanner.needle()), needle.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(),
                        252,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_true_2!(scanner.found(), c"../../test/unittests/heap/cppgc/stack-unittest.cc", c"scanner->found()", 253);
    }
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING6_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_iterate_pointers_finds_parameter_nesting6_test_test_info() {
    *GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING6_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCStackTest".p(), rt::zeroed!(allocator<i8>))).0), c"IteratePointersFindsParameterNesting6".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 248)).0), get_type_id_gc_stack_test(), SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 248), SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 248), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCStackTestIteratePointersFindsParameterNesting6Test>(TestFactoryImpl::<GCStackTestIteratePointersFindsParameterNesting6Test>::new_gc_stack_test_iterate_pointers_finds_parameter_nesting6_test())).0).release().cast())
    };
}

impl GCStackTestIteratePointersFindsParameterNesting6Test {
    #[inline]
    pub unsafe fn construct(&self) {
        GCStackTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING6_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCStackTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting6TestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting6Test),
    pub delete: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting6Test),
    pub set_up: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting6Test),
    pub tear_down: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting6Test),
    pub test_body: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting6Test),
    pub setup:
        unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting6Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING6_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIteratePointersFindsParameterNesting6TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCStackTestIteratePointersFindsParameterNesting6TestVtable {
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
pub struct GCStackTestIteratePointersFindsParameterNesting7Test {
    pub base: GCStackTest,
}

rt::derives!(GCStackTestIteratePointersFindsParameterNesting7Test, base: GCStackTest);

impl GCStackTestIteratePointersFindsParameterNesting7Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<StackScanner, default_delete<StackScanner>>, scanner = make_unique::<_, unique_ptr<StackScanner, default_delete<StackScanner>>>(StackScanner::new()));
        let needle = recursively_pass_on_parameter(7, scanner.needle().cast(), self.get_stack(), scanner.get().cast());
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_void::<i32>(c"scanner->needle()".p(), c"needle".p(), Ptr::to(&mut scanner.needle()), needle.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(),
                        260,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_true_2!(scanner.found(), c"../../test/unittests/heap/cppgc/stack-unittest.cc", c"scanner->found()", 261);
    }
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING7_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_iterate_pointers_finds_parameter_nesting7_test_test_info() {
    *GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING7_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCStackTest".p(), rt::zeroed!(allocator<i8>))).0), c"IteratePointersFindsParameterNesting7".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 256)).0), get_type_id_gc_stack_test(), SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 256), SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 256), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCStackTestIteratePointersFindsParameterNesting7Test>(TestFactoryImpl::<GCStackTestIteratePointersFindsParameterNesting7Test>::new_gc_stack_test_iterate_pointers_finds_parameter_nesting7_test())).0).release().cast())
    };
}

impl GCStackTestIteratePointersFindsParameterNesting7Test {
    #[inline]
    pub unsafe fn construct(&self) {
        GCStackTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING7_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCStackTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting7TestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting7Test),
    pub delete: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting7Test),
    pub set_up: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting7Test),
    pub tear_down: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting7Test),
    pub test_body: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting7Test),
    pub setup:
        unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting7Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING7_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIteratePointersFindsParameterNesting7TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCStackTestIteratePointersFindsParameterNesting7TestVtable {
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

// Disabled on msvc, due to miscompilation, see https://crbug.com/v8/10658.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting8Test {
    pub base: GCStackTest,
}

rt::derives!(GCStackTestIteratePointersFindsParameterNesting8Test, base: GCStackTest);

impl GCStackTestIteratePointersFindsParameterNesting8Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<StackScanner, default_delete<StackScanner>>, scanner = make_unique::<_, unique_ptr<StackScanner, default_delete<StackScanner>>>(StackScanner::new()));
        let needle = recursively_pass_on_parameter(8, scanner.needle().cast(), self.get_stack(), scanner.get().cast());
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_void::<i32>(c"scanner->needle()".p(), c"needle".p(), Ptr::to(&mut scanner.needle()), needle.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(),
                        270,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_true_2!(scanner.found(), c"../../test/unittests/heap/cppgc/stack-unittest.cc", c"scanner->found()", 271);
    }
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING8_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_iterate_pointers_finds_parameter_nesting8_test_test_info() {
    *GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING8_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCStackTest".p(), rt::zeroed!(allocator<i8>))).0), c"IteratePointersFindsParameterNesting8".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 266)).0), get_type_id_gc_stack_test(), SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 266), SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 266), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCStackTestIteratePointersFindsParameterNesting8Test>(TestFactoryImpl::<GCStackTestIteratePointersFindsParameterNesting8Test>::new_gc_stack_test_iterate_pointers_finds_parameter_nesting8_test())).0).release().cast())
    };
}

impl GCStackTestIteratePointersFindsParameterNesting8Test {
    #[inline]
    pub unsafe fn construct(&self) {
        GCStackTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING8_TEST_VTABLE));
        // Disabled on msvc, due to miscompilation, see https://crbug.com/v8/10658.
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCStackTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting8TestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting8Test),
    pub delete: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting8Test),
    pub set_up: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting8Test),
    pub tear_down: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting8Test),
    pub test_body: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting8Test),
    pub setup:
        unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING8_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIteratePointersFindsParameterNesting8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCStackTestIteratePointersFindsParameterNesting8TestVtable {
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

#[inline(never)]
pub unsafe fn iterate_pointers_no_mangling(stack: Ptr<Stack>, visitor: Ptr<StackVisitor>) {
    stack.iterate_pointers_for_testing(visitor);
}

pub unsafe fn iterate_pointers_no_mangling_plain(p0: *mut Stack, p1: *mut StackVisitor) {
    iterate_pointers_no_mangling(Ptr::new(p0), Ptr::new(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsCalleeSavedRegistersTest {
    pub base: GCStackTest,
}

rt::derives!(GCStackTestIteratePointersFindsCalleeSavedRegistersTest, base: GCStackTest);

impl GCStackTestIteratePointersFindsCalleeSavedRegistersTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<StackScanner, default_delete<StackScanner>>, scanner = make_unique::<_, unique_ptr<StackScanner, default_delete<StackScanner>>>(StackScanner::new()));
        asm_mov_5f955880();
        asm_mov_2d9b15e6();
        asm_mov_d9bd898f();
        asm_mov_12975e80();
        asm_mov_05cd3ef5();
        // Keep local raw pointers to keep instruction sequences small below.
        let local_stack = self.get_stack();
        let local_scanner = scanner.get();
        local_scanner.reset();
        GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_5 { local_stack, local_scanner }.call();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(local_scanner.found()),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<55>(Ptr::new(rt::literal(
                        b"pointer in callee-saved register not found. register: \0",
                    )))
                    .shl_i8_array::<4>(Ptr::new(rt::literal(b"rbx\0")))
                    .shl_fn(Some(endl_plain));
                let a_2 = string_view::of(c"../../test/unittests/heap/cppgc/stack-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"local_scanner->found()".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a_2,
                        377,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(a);
            }
        }
        local_scanner.reset();
        GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_2 { local_stack, local_scanner }.call();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(local_scanner.found()),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<55>(Ptr::new(rt::literal(
                        b"pointer in callee-saved register not found. register: \0",
                    )))
                    .shl_i8_array::<4>(Ptr::new(rt::literal(b"r12\0")))
                    .shl_fn(Some(endl_plain));
                let a_2 = string_view::of(c"../../test/unittests/heap/cppgc/stack-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"local_scanner->found()".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a_2,
                        377,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(a);
            }
        }
        local_scanner.reset();
        GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure { local_stack, local_scanner }.call();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(local_scanner.found()),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<55>(Ptr::new(rt::literal(
                        b"pointer in callee-saved register not found. register: \0",
                    )))
                    .shl_i8_array::<4>(Ptr::new(rt::literal(b"r13\0")))
                    .shl_fn(Some(endl_plain));
                let a_2 = string_view::of(c"../../test/unittests/heap/cppgc/stack-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"local_scanner->found()".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a_2,
                        377,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(a);
            }
        }
        local_scanner.reset();
        GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_3 { local_stack, local_scanner }.call();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(local_scanner.found()),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<55>(Ptr::new(rt::literal(
                        b"pointer in callee-saved register not found. register: \0",
                    )))
                    .shl_i8_array::<4>(Ptr::new(rt::literal(b"r14\0")))
                    .shl_fn(Some(endl_plain));
                let a_2 = string_view::of(c"../../test/unittests/heap/cppgc/stack-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"local_scanner->found()".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a_2,
                        377,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(a);
            }
        }
        local_scanner.reset();
        GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_4 { local_stack, local_scanner }.call();
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(local_scanner.found()),
                expected_result: true
            }
        );
        if !gtest_are_.to_bool() {
            rt::object!(t = Message::construct());
            let a = t
                .shl_i8_array::<55>(Ptr::new(rt::literal(b"pointer in callee-saved register not found. register: \0")))
                .shl_i8_array::<4>(Ptr::new(rt::literal(b"r15\0")))
                .shl_fn(Some(endl_plain));
            let a_2 = string_view::of(c"../../test/unittests/heap/cppgc/stack-unittest.cc");
            rt::object!(
                string,
                t_2 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"local_scanner->found()".p(),
                    c"false".p(),
                    c"true".p()
                )
            );
            rt::object!(
                t_3 = AssertHelper::construct_string_view(
                    TestPartResultType::NonFatalFailure,
                    a_2,
                    377,
                    t_2.to_basic_string_view()
                )
            );
            t_3.assign(a);
        }
    }
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_CALLEE_SAVED_REGISTERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_iterate_pointers_finds_callee_saved_registers_test_test_info() {
    *GC_STACK_TEST_ITERATE_POINTERS_FINDS_CALLEE_SAVED_REGISTERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCStackTest".p(), rt::zeroed!(allocator<i8>))).0), c"IteratePointersFindsCalleeSavedRegisters".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 333)).0), get_type_id_gc_stack_test(), SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 333), SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(), 333), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCStackTestIteratePointersFindsCalleeSavedRegistersTest>(TestFactoryImpl::<GCStackTestIteratePointersFindsCalleeSavedRegistersTest>::new_gc_stack_test_iterate_pointers_finds_callee_saved_registers_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure {
    pub local_stack: Ptr<Stack>,
    pub local_scanner: Ptr<StackScanner>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_2 {
    pub local_stack: Ptr<Stack>,
    pub local_scanner: Ptr<StackScanner>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_3 {
    pub local_stack: Ptr<Stack>,
    pub local_scanner: Ptr<StackScanner>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_4 {
    pub local_stack: Ptr<Stack>,
    pub local_scanner: Ptr<StackScanner>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_5 {
    pub local_stack: Ptr<Stack>,
    pub local_scanner: Ptr<StackScanner>,
}

impl GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_5 {
    #[inline(never)]
    pub unsafe fn call(&self) {
        asm_mov_mov_mov_4f470f1a(
            self.local_scanner.needle().raw() as *mut rt::c_void,
            self.local_stack.raw() as *mut rt::c_void,
            self.local_scanner.raw() as *mut rt::c_void,
            Ptr::new(rt::stub(rt::fn_address(
                iterate_pointers_no_mangling_plain as unsafe fn(*mut Stack, *mut StackVisitor),
            )) as *mut rt::c_void)
            .raw(),
        );
    }
}

impl GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_3 {
    #[inline(never)]
    pub unsafe fn call(&self) {
        asm_mov_mov_mov_09ad0832(
            self.local_scanner.needle().raw() as *mut rt::c_void,
            self.local_stack.raw() as *mut rt::c_void,
            self.local_scanner.raw() as *mut rt::c_void,
            Ptr::new(rt::stub(rt::fn_address(
                iterate_pointers_no_mangling_plain as unsafe fn(*mut Stack, *mut StackVisitor),
            )) as *mut rt::c_void)
            .raw(),
        );
    }
}

impl GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure {
    #[inline(never)]
    pub unsafe fn call(&self) {
        asm_mov_mov_mov_ea938657(
            self.local_scanner.needle().raw() as *mut rt::c_void,
            self.local_stack.raw() as *mut rt::c_void,
            self.local_scanner.raw() as *mut rt::c_void,
            Ptr::new(rt::stub(rt::fn_address(
                iterate_pointers_no_mangling_plain as unsafe fn(*mut Stack, *mut StackVisitor),
            )) as *mut rt::c_void)
            .raw(),
        );
    }
}

impl GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_2 {
    #[inline(never)]
    pub unsafe fn call(&self) {
        asm_mov_mov_mov_35af0126(
            self.local_scanner.needle().raw() as *mut rt::c_void,
            self.local_stack.raw() as *mut rt::c_void,
            self.local_scanner.raw() as *mut rt::c_void,
            Ptr::new(rt::stub(rt::fn_address(
                iterate_pointers_no_mangling_plain as unsafe fn(*mut Stack, *mut StackVisitor),
            )) as *mut rt::c_void)
            .raw(),
        );
    }
}

impl GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_4 {
    #[inline(never)]
    pub unsafe fn call(&self) {
        asm_mov_mov_mov_70ffdb17(
            self.local_scanner.needle().raw() as *mut rt::c_void,
            self.local_stack.raw() as *mut rt::c_void,
            self.local_scanner.raw() as *mut rt::c_void,
            Ptr::new(rt::stub(rt::fn_address(
                iterate_pointers_no_mangling_plain as unsafe fn(*mut Stack, *mut StackVisitor),
            )) as *mut rt::c_void)
            .raw(),
        );
    }
}

impl GCStackTestIteratePointersFindsCalleeSavedRegistersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCStackTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GC_STACK_TEST_ITERATE_POINTERS_FINDS_CALLEE_SAVED_REGISTERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCStackTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsCalleeSavedRegistersTestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIteratePointersFindsCalleeSavedRegistersTest),
    pub delete: unsafe fn(*mut GCStackTestIteratePointersFindsCalleeSavedRegistersTest),
    pub set_up: unsafe fn(*mut GCStackTestIteratePointersFindsCalleeSavedRegistersTest),
    pub tear_down: unsafe fn(*mut GCStackTestIteratePointersFindsCalleeSavedRegistersTest),
    pub test_body: unsafe fn(*mut GCStackTestIteratePointersFindsCalleeSavedRegistersTest),
    pub setup:
        unsafe fn(*mut GCStackTestIteratePointersFindsCalleeSavedRegistersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_CALLEE_SAVED_REGISTERS_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIteratePointersFindsCalleeSavedRegistersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCStackTestIteratePointersFindsCalleeSavedRegistersTestVtable {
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
pub struct CheckStackAlignmentVisitor {
    pub base: StackVisitor,
}

rt::derives!(CheckStackAlignmentVisitor, base: StackVisitor);

impl CheckStackAlignmentVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: StackVisitor::new() };
        this.vptr = Ptr::new(rt::table!(CHECK_STACK_ALIGNMENT_VISITOR_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CheckStackAlignmentVisitorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { StackVisitor::destroy(self); }

    #[inline]
    pub unsafe fn visit_pointer(&self, p1: Ptr<rt::c_void>) {
        let mut f: [f32; 4] = [0.0f64 as f32, 0.0, 0.0, 0.0];
        let mut xmm: rt::x86::__m128 = rt::zeroed!(rt::x86::__m128);
        rt::store_volatile(xmm.p(), rt::x86::_mm_load_ps(f.p().raw() as *mut f32));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckStackAlignmentVisitorVtable {
    pub destroy: unsafe fn(*mut CheckStackAlignmentVisitor),
    pub delete: unsafe fn(*mut CheckStackAlignmentVisitor),
    pub visit_pointer: unsafe fn(*mut CheckStackAlignmentVisitor, *const rt::c_void),
}

pub static CHECK_STACK_ALIGNMENT_VISITOR_VTABLE: rt::Const<(rt::VTable<CheckStackAlignmentVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CheckStackAlignmentVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_pointer: |p0, p1| unsafe { (*p0).visit_pointer(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestStackAlignmentTest {
    pub base: GCStackTest,
}

rt::derives!(GCStackTestStackAlignmentTest, base: GCStackTest);

impl GCStackTestStackAlignmentTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<CheckStackAlignmentVisitor, default_delete<CheckStackAlignmentVisitor>>, checker = make_unique::<_, unique_ptr<CheckStackAlignmentVisitor, default_delete<CheckStackAlignmentVisitor>>>(CheckStackAlignmentVisitor::new()));
        self.get_stack().iterate_pointers_for_testing(checker.get().cast());
    }
}

pub static GC_STACK_TEST_STACK_ALIGNMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_stack_alignment_test_test_info() {
    *GC_STACK_TEST_STACK_ALIGNMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GCStackTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"StackAlignment".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    470,
                ))
                .0,
            ),
            get_type_id_gc_stack_test(),
            SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(),
                470,
            ),
            SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".p(),
                470,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGCStackTestStackAlignmentTest>(
                    TestFactoryImpl::<GCStackTestStackAlignmentTest>::new_gc_stack_test_stack_alignment_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GCStackTestStackAlignmentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCStackTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GC_STACK_TEST_STACK_ALIGNMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCStackTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestStackAlignmentTestVtable {
    pub destroy: unsafe fn(*mut GCStackTestStackAlignmentTest),
    pub delete: unsafe fn(*mut GCStackTestStackAlignmentTest),
    pub set_up: unsafe fn(*mut GCStackTestStackAlignmentTest),
    pub tear_down: unsafe fn(*mut GCStackTestStackAlignmentTest),
    pub test_body: unsafe fn(*mut GCStackTestStackAlignmentTest),
    pub setup: unsafe fn(*mut GCStackTestStackAlignmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_STACK_ALIGNMENT_TEST_VTABLE: rt::Const<(rt::VTable<GCStackTestStackAlignmentTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GCStackTestStackAlignmentTestVtable {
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
