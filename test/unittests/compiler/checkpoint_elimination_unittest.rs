// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/checkpoint-elimination-unittest.cc

use std::ptr;
use crate::lib::memory::{UniquePtrCheckpointEliminationTestCheckpointChainTest, allocator, make_unique};
use crate::lib::string::string;
use crate::src::base::flags::Flags;
use crate::src::compiler::checkpoint_elimination::CheckpointElimination;
use crate::src::compiler::graph_reducer::{AdvancedReducerEditor, Reduction};
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::test_::unittests::compiler::graph_reducer_unittest::MockAdvancedReducerEditor;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_checkpoint_elimination_test;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_nice_strict::StrictMock;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true, expect_eq_5,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckpointEliminationTest {
    pub base: GraphTest,
}

rt::derives!(CheckpointEliminationTest, base: GraphTest);

impl CheckpointEliminationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CHECKPOINT_ELIMINATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphTest::destroy(self); }

    #[inline]
    pub unsafe fn reduce_advanced_reducer_editor(
        &self,
        editor: Ptr<AdvancedReducerEditor>,
        node: Ptr<Node>,
    ) -> Reduction {
        rt::local!(reducer = CheckpointElimination::construct(editor));
        reducer.reduce(node)
    }

    #[inline]
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        self.reduce_advanced_reducer_editor(editor.cast(), node)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckpointEliminationTestVtable {
    pub destroy: unsafe fn(*mut CheckpointEliminationTest),
    pub delete: unsafe fn(*mut CheckpointEliminationTest),
    pub set_up: unsafe fn(*mut CheckpointEliminationTest),
    pub tear_down: unsafe fn(*mut CheckpointEliminationTest),
    pub test_body: unsafe fn(*mut CheckpointEliminationTest),
    pub setup: unsafe fn(*mut CheckpointEliminationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CHECKPOINT_ELIMINATION_TEST_VTABLE: rt::Const<(rt::VTable<CheckpointEliminationTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CheckpointEliminationTestVtable {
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

pub static OP_NO_WRITE: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_op_no_write() {
    OP_NO_WRITE.start().construct(
        0,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
        c"OpNoWrite".p(),
        0,
        1,
        0,
        0,
        1,
        0,
    );
}

// -----------------------------------------------------------------------------
// Checkpoint

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckpointEliminationTestCheckpointChainTest {
    pub base: CheckpointEliminationTest,
}

rt::derives!(CheckpointEliminationTestCheckpointChainTest, base: CheckpointEliminationTest);

impl CheckpointEliminationTestCheckpointChainTest {
    pub unsafe fn test_body(&self) {
        let control = self.graph().start();
        let frame_state = self.empty_frame_state();
        let checkpoint1 =
            self.graph().new_node_with_3_nodes(self.common().checkpoint(), frame_state, self.graph().start(), control);
        let effect_link = self.graph().new_node_with_node(OP_NO_WRITE.p(), checkpoint1);
        let checkpoint2 =
            self.graph().new_node_with_3_nodes(self.common().checkpoint(), frame_state, effect_link, control);
        let r = self.reduce(checkpoint2);
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/checkpoint-elimination-unittest.cc",
            c"r.Changed()",
            53
        );
        expect_eq_5!(
            effect_link.p(),
            Ptr::to(&mut r.replacement()),
            c"effect_link",
            c"r.replacement()",
            c"../../test/unittests/compiler/checkpoint-elimination-unittest.cc",
            54
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CheckpointEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckpointChain".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/checkpoint-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 44)).0), get_type_id_checkpoint_elimination_test(), SuiteApiResolver::<CheckpointEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/checkpoint-elimination-unittest.cc".p(), 44), SuiteApiResolver::<CheckpointEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/checkpoint-elimination-unittest.cc".p(), 44), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCheckpointEliminationTestCheckpointChainTest>(TestFactoryImpl::<CheckpointEliminationTestCheckpointChainTest>::new_checkpoint_elimination_test_checkpoint_chain_test())).0).release().cast())
    };
}

impl CheckpointEliminationTestCheckpointChainTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CheckpointEliminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CHECKPOINT_ELIMINATION_TEST_CHECKPOINT_CHAIN_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // Checkpoint
    }

    #[inline]
    pub unsafe fn destroy(&self) { CheckpointEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckpointEliminationTestCheckpointChainTestVtable {
    pub destroy: unsafe fn(*mut CheckpointEliminationTestCheckpointChainTest),
    pub delete: unsafe fn(*mut CheckpointEliminationTestCheckpointChainTest),
    pub set_up: unsafe fn(*mut CheckpointEliminationTestCheckpointChainTest),
    pub tear_down: unsafe fn(*mut CheckpointEliminationTestCheckpointChainTest),
    pub test_body: unsafe fn(*mut CheckpointEliminationTestCheckpointChainTest),
    pub setup: unsafe fn(*mut CheckpointEliminationTestCheckpointChainTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CHECKPOINT_ELIMINATION_TEST_CHECKPOINT_CHAIN_TEST_VTABLE: rt::Const<(
    rt::VTable<CheckpointEliminationTestCheckpointChainTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CheckpointEliminationTestCheckpointChainTestVtable {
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
