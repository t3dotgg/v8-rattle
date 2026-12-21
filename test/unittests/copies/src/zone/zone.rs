// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone.h

use crate::lib::functional::{__policy_storage, function, function_4};
use crate::lib::string_view::string_view;
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::ObservableNodeState;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::objects::code_kind::CodeKind;
use crate::src::zone::zone::Zone;
use crate::test_::common::node_observer_tester::ModificationObserver;
use crate::test_::unittests::compiler::sloppy_equality_unittest::{
    TestSloppyEqualityFactoryOperatorChangeClosure, TestSloppyEqualityFactoryOperatorChangeClosure_2,
};
use crate::test_::unittests::compiler::value_numbering_reducer_unittest::TestOperator;
use rt::{Place as _, Ptr, Text as _};

impl Zone {
    /// Allocates memory for T instance and constructs object by calling respective
    /// Args... constructor.
    ///
    /// When V8_ENABLE_PRECISE_ZONE_STATS is defined, the allocated bytes are
    /// associated with the T type.
    #[inline]
    pub unsafe fn make_optimized_compilation_info(
        &self,
        debug_name: string_view,
        zone: Ptr<Self>,
        code_kind: CodeKind,
        builtin: Builtin,
    ) -> Ptr<OptimizedCompilationInfo> {
        let memory = self.allocate(size_of::<OptimizedCompilationInfo>());
        let p = memory.cast::<OptimizedCompilationInfo>();
        p.construct(debug_name, zone, code_kind, builtin);
        p
    }

    #[inline]
    pub unsafe fn make_with_args_modification_observer(
        &self,
        args: Ptr<TestSloppyEqualityFactoryOperatorChangeClosure>,
        args_2: Ptr<TestSloppyEqualityFactoryOperatorChangeClosure_2>,
    ) -> Ptr<ModificationObserver> {
        let memory = self.allocate(size_of::<ModificationObserver>());
        let p = memory.cast::<ModificationObserver>();
        rt::object!(
            function<*const __policy_storage, *const Node>,
            t = function::<*const __policy_storage, *const Node>::construct::<
                TestSloppyEqualityFactoryOperatorChangeClosure,
            >(*args)
        );
        rt::object!(
            function_4<*const Node, *const ObservableNodeState, i32>,
            t_2 = function_4::<*const Node, *const ObservableNodeState, i32>::construct::<
                TestSloppyEqualityFactoryOperatorChangeClosure_2,
            >(*args_2)
        );
        p.construct(t, t_2);
        p
    }

    #[inline]
    pub unsafe fn make_test_operator(
        &self,
        opcode: u16,
        properties: Flags<OperatorProperty, u8>,
        value_in: usize,
        value_out: usize,
    ) -> Ptr<TestOperator> {
        let memory = self.allocate(size_of::<TestOperator>());
        let p = memory.cast::<TestOperator>();
        p.construct(opcode, properties, value_in, value_out);
        p
    }
}
