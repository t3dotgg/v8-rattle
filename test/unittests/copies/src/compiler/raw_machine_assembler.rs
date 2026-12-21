// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/raw-machine-assembler.h

use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::optional_3;
use crate::lib::utility::pair;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{Int32T, TNode};
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use rt::{Place as _, Ptr, Text as _};

impl RawMachineAssembler {
    /// Call to a C function.
    #[inline]
    pub unsafe fn call_c_function(&self, function: Ptr<Node>, return_type: optional_3<MachineType>) -> Ptr<Node> {
        self.call_c_function_with_args(function, return_type, initializer_list::new())
    }

    #[inline]
    pub unsafe fn call_c_function_with_20_cargs(
        &self,
        function: Ptr<Node>,
        return_type: optional_3<MachineType>,
        cargs: pair<MachineType, Ptr<Node>>,
        cargs_2: pair<MachineType, Ptr<Node>>,
        cargs_3: pair<MachineType, Ptr<Node>>,
        cargs_4: pair<MachineType, Ptr<Node>>,
        cargs_5: pair<MachineType, Ptr<Node>>,
        cargs_6: pair<MachineType, Ptr<Node>>,
        cargs_7: pair<MachineType, Ptr<Node>>,
        cargs_8: pair<MachineType, Ptr<Node>>,
        cargs_9: pair<MachineType, Ptr<Node>>,
        cargs_10: pair<MachineType, Ptr<Node>>,
        cargs_11: pair<MachineType, Ptr<Node>>,
        cargs_12: pair<MachineType, Ptr<Node>>,
        cargs_13: pair<MachineType, Ptr<Node>>,
        cargs_14: pair<MachineType, Ptr<Node>>,
        cargs_15: pair<MachineType, Ptr<Node>>,
        cargs_16: pair<MachineType, Ptr<Node>>,
        cargs_17: pair<MachineType, Ptr<Node>>,
        cargs_18: pair<MachineType, Ptr<Node>>,
        cargs_19: pair<MachineType, Ptr<Node>>,
        cargs_20: pair<MachineType, Ptr<Node>>,
    ) -> Ptr<Node> {
        self.call_c_function_with_args(
            function,
            return_type,
            initializer_list::of(&[
                cargs, cargs_2, cargs_3, cargs_4, cargs_5, cargs_6, cargs_7, cargs_8, cargs_9, cargs_10, cargs_11,
                cargs_12, cargs_13, cargs_14, cargs_15, cargs_16, cargs_17, cargs_18, cargs_19, cargs_20,
            ]),
        )
    }

    #[inline]
    pub unsafe fn call_c_function_with_11_cargs(
        &self,
        function: Ptr<Node>,
        return_type: optional_3<MachineType>,
        cargs: pair<MachineType, Ptr<Node>>,
        cargs_2: pair<MachineType, Ptr<Node>>,
        cargs_3: pair<MachineType, Ptr<Node>>,
        cargs_4: pair<MachineType, Ptr<Node>>,
        cargs_5: pair<MachineType, Ptr<Node>>,
        cargs_6: pair<MachineType, Ptr<Node>>,
        cargs_7: pair<MachineType, Ptr<Node>>,
        cargs_8: pair<MachineType, Ptr<Node>>,
        cargs_9: pair<MachineType, Ptr<Node>>,
        cargs_10: pair<MachineType, Ptr<Node>>,
        cargs_11: pair<MachineType, Ptr<Node>>,
    ) -> Ptr<Node> {
        self.call_c_function_with_args(
            function,
            return_type,
            initializer_list::of(&[
                cargs, cargs_2, cargs_3, cargs_4, cargs_5, cargs_6, cargs_7, cargs_8, cargs_9, cargs_10, cargs_11,
            ]),
        )
    }

    #[inline]
    pub unsafe fn call_c_function_with_10_cargs(
        &self,
        function: Ptr<Node>,
        return_type: optional_3<MachineType>,
        cargs: pair<MachineType, Ptr<Node>>,
        cargs_2: pair<MachineType, Ptr<Node>>,
        cargs_3: pair<MachineType, Ptr<Node>>,
        cargs_4: pair<MachineType, Ptr<Node>>,
        cargs_5: pair<MachineType, Ptr<Node>>,
        cargs_6: pair<MachineType, Ptr<Node>>,
        cargs_7: pair<MachineType, Ptr<Node>>,
        cargs_8: pair<MachineType, Ptr<Node>>,
        cargs_9: pair<MachineType, Ptr<Node>>,
        cargs_10: pair<MachineType, Ptr<Node>>,
    ) -> Ptr<Node> {
        self.call_c_function_with_args(
            function,
            return_type,
            initializer_list::of(&[
                cargs, cargs_2, cargs_3, cargs_4, cargs_5, cargs_6, cargs_7, cargs_8, cargs_9, cargs_10,
            ]),
        )
    }

    #[inline]
    pub unsafe fn call_c_function_with_9_cargs(
        &self,
        function: Ptr<Node>,
        return_type: optional_3<MachineType>,
        cargs: pair<MachineType, Ptr<Node>>,
        cargs_2: pair<MachineType, Ptr<Node>>,
        cargs_3: pair<MachineType, Ptr<Node>>,
        cargs_4: pair<MachineType, Ptr<Node>>,
        cargs_5: pair<MachineType, Ptr<Node>>,
        cargs_6: pair<MachineType, Ptr<Node>>,
        cargs_7: pair<MachineType, Ptr<Node>>,
        cargs_8: pair<MachineType, Ptr<Node>>,
        cargs_9: pair<MachineType, Ptr<Node>>,
    ) -> Ptr<Node> {
        self.call_c_function_with_args(
            function,
            return_type,
            initializer_list::of(&[cargs, cargs_2, cargs_3, cargs_4, cargs_5, cargs_6, cargs_7, cargs_8, cargs_9]),
        )
    }

    #[inline]
    pub unsafe fn call_c_function_with_8_cargs(
        &self,
        function: Ptr<Node>,
        return_type: optional_3<MachineType>,
        cargs: pair<MachineType, Ptr<Node>>,
        cargs_2: pair<MachineType, Ptr<Node>>,
        cargs_3: pair<MachineType, Ptr<Node>>,
        cargs_4: pair<MachineType, Ptr<Node>>,
        cargs_5: pair<MachineType, Ptr<Node>>,
        cargs_6: pair<MachineType, Ptr<Node>>,
        cargs_7: pair<MachineType, Ptr<Node>>,
        cargs_8: pair<MachineType, Ptr<Node>>,
    ) -> Ptr<Node> {
        self.call_c_function_with_args(
            function,
            return_type,
            initializer_list::of(&[cargs, cargs_2, cargs_3, cargs_4, cargs_5, cargs_6, cargs_7, cargs_8]),
        )
    }

    #[inline]
    pub unsafe fn call_c_function_with_3_cargs(
        &self,
        function: Ptr<Node>,
        return_type: optional_3<MachineType>,
        cargs: pair<MachineType, Ptr<Node>>,
        cargs_2: pair<MachineType, Ptr<Node>>,
        cargs_3: pair<MachineType, Ptr<Node>>,
    ) -> Ptr<Node> {
        self.call_c_function_with_args(function, return_type, initializer_list::of(&[cargs, cargs_2, cargs_3]))
    }

    #[inline]
    pub unsafe fn call_c_function_with_2_cargs(
        &self,
        function: Ptr<Node>,
        return_type: optional_3<MachineType>,
        cargs: pair<MachineType, Ptr<Node>>,
        cargs_2: pair<MachineType, Ptr<Node>>,
    ) -> Ptr<Node> {
        self.call_c_function_with_args(function, return_type, initializer_list::of(&[cargs, cargs_2]))
    }

    #[inline]
    pub unsafe fn call_c_function_with_carg(
        &self,
        function: Ptr<Node>,
        return_type: optional_3<MachineType>,
        cargs: pair<MachineType, Ptr<Node>>,
    ) -> Ptr<Node> {
        self.call_c_function_with_args(function, return_type, initializer_list::of(&[cargs]))
    }

    #[inline]
    pub unsafe fn add_node_with_n1_int32_t(&self, op: Ptr<Operator>, n1: Ptr<Node>, args: TNode<Int32T>) -> Ptr<Node> {
        let mut buffer: [Ptr<Node>; 2] = [n1, args.to_node_ptr()];
        self.add_node_with_input_count(op, (1usize + 1) as i32, buffer.p().cast())
    }
}
