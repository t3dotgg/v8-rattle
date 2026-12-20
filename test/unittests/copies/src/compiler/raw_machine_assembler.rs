// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/raw-machine-assembler.h

use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::pair;
use crate::lib::initializer_list::initializer_list_pair_MachineType_Node_ptr;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{Int32T, TNode};
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;

impl RawMachineAssembler {
    /// Call to a C function.
    #[inline]
    pub unsafe fn CallCFunction(
        this: *mut Self,
        function: *mut Node,
        return_type: __Cr_optional_15d95<MachineType>,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr::new(),
        )
    }

    #[inline]
    pub unsafe fn CallCFunction_f750(
        this: *mut Self,
        function: *mut Node,
        return_type: __Cr_optional_15d95<MachineType>,
        cargs: pair<MachineType, *mut Node>,
        cargs_4: pair<MachineType, *mut Node>,
        cargs_5: pair<MachineType, *mut Node>,
        cargs_6: pair<MachineType, *mut Node>,
        cargs_7: pair<MachineType, *mut Node>,
        cargs_8: pair<MachineType, *mut Node>,
        cargs_9: pair<MachineType, *mut Node>,
        cargs_10: pair<MachineType, *mut Node>,
        cargs_11: pair<MachineType, *mut Node>,
        cargs_12: pair<MachineType, *mut Node>,
        cargs_13: pair<MachineType, *mut Node>,
        cargs_14: pair<MachineType, *mut Node>,
        cargs_15: pair<MachineType, *mut Node>,
        cargs_16: pair<MachineType, *mut Node>,
        cargs_17: pair<MachineType, *mut Node>,
        cargs_18: pair<MachineType, *mut Node>,
        cargs_19: pair<MachineType, *mut Node>,
        cargs_20: pair<MachineType, *mut Node>,
        cargs_21: pair<MachineType, *mut Node>,
        cargs_22: pair<MachineType, *mut Node>,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[
                    cargs, cargs_4, cargs_5, cargs_6, cargs_7, cargs_8, cargs_9, cargs_10, cargs_11, cargs_12,
                    cargs_13, cargs_14, cargs_15, cargs_16, cargs_17, cargs_18, cargs_19, cargs_20, cargs_21, cargs_22,
                ] as *const [pair<MachineType, *mut Node>; 20]
                    as *const pair<MachineType, *mut Node>,
                __size_: 20,
            },
        )
    }

    #[inline]
    pub unsafe fn CallCFunction_68f5(
        this: *mut Self,
        function: *mut Node,
        return_type: __Cr_optional_15d95<MachineType>,
        cargs: pair<MachineType, *mut Node>,
        cargs_4: pair<MachineType, *mut Node>,
        cargs_5: pair<MachineType, *mut Node>,
        cargs_6: pair<MachineType, *mut Node>,
        cargs_7: pair<MachineType, *mut Node>,
        cargs_8: pair<MachineType, *mut Node>,
        cargs_9: pair<MachineType, *mut Node>,
        cargs_10: pair<MachineType, *mut Node>,
        cargs_11: pair<MachineType, *mut Node>,
        cargs_12: pair<MachineType, *mut Node>,
        cargs_13: pair<MachineType, *mut Node>,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[
                    cargs, cargs_4, cargs_5, cargs_6, cargs_7, cargs_8, cargs_9, cargs_10, cargs_11, cargs_12, cargs_13,
                ] as *const [pair<MachineType, *mut Node>; 11]
                    as *const pair<MachineType, *mut Node>,
                __size_: 11,
            },
        )
    }

    #[inline]
    pub unsafe fn CallCFunction_487e(
        this: *mut Self,
        function: *mut Node,
        return_type: __Cr_optional_15d95<MachineType>,
        cargs: pair<MachineType, *mut Node>,
        cargs_4: pair<MachineType, *mut Node>,
        cargs_5: pair<MachineType, *mut Node>,
        cargs_6: pair<MachineType, *mut Node>,
        cargs_7: pair<MachineType, *mut Node>,
        cargs_8: pair<MachineType, *mut Node>,
        cargs_9: pair<MachineType, *mut Node>,
        cargs_10: pair<MachineType, *mut Node>,
        cargs_11: pair<MachineType, *mut Node>,
        cargs_12: pair<MachineType, *mut Node>,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[cargs, cargs_4, cargs_5, cargs_6, cargs_7, cargs_8, cargs_9, cargs_10, cargs_11, cargs_12]
                    as *const [pair<MachineType, *mut Node>; 10]
                    as *const pair<MachineType, *mut Node>,
                __size_: 10,
            },
        )
    }

    #[inline]
    pub unsafe fn CallCFunction_8824(
        this: *mut Self,
        function: *mut Node,
        return_type: __Cr_optional_15d95<MachineType>,
        cargs: pair<MachineType, *mut Node>,
        cargs_4: pair<MachineType, *mut Node>,
        cargs_5: pair<MachineType, *mut Node>,
        cargs_6: pair<MachineType, *mut Node>,
        cargs_7: pair<MachineType, *mut Node>,
        cargs_8: pair<MachineType, *mut Node>,
        cargs_9: pair<MachineType, *mut Node>,
        cargs_10: pair<MachineType, *mut Node>,
        cargs_11: pair<MachineType, *mut Node>,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[cargs, cargs_4, cargs_5, cargs_6, cargs_7, cargs_8, cargs_9, cargs_10, cargs_11]
                    as *const [pair<MachineType, *mut Node>; 9]
                    as *const pair<MachineType, *mut Node>,
                __size_: 9,
            },
        )
    }

    #[inline]
    pub unsafe fn CallCFunction_ba01(
        this: *mut Self,
        function: *mut Node,
        return_type: __Cr_optional_15d95<MachineType>,
        cargs: pair<MachineType, *mut Node>,
        cargs_4: pair<MachineType, *mut Node>,
        cargs_5: pair<MachineType, *mut Node>,
        cargs_6: pair<MachineType, *mut Node>,
        cargs_7: pair<MachineType, *mut Node>,
        cargs_8: pair<MachineType, *mut Node>,
        cargs_9: pair<MachineType, *mut Node>,
        cargs_10: pair<MachineType, *mut Node>,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[cargs, cargs_4, cargs_5, cargs_6, cargs_7, cargs_8, cargs_9, cargs_10]
                    as *const [pair<MachineType, *mut Node>; 8]
                    as *const pair<MachineType, *mut Node>,
                __size_: 8,
            },
        )
    }

    #[inline]
    pub unsafe fn CallCFunction_c18e(
        this: *mut Self,
        function: *mut Node,
        return_type: __Cr_optional_15d95<MachineType>,
        cargs: pair<MachineType, *mut Node>,
        cargs_4: pair<MachineType, *mut Node>,
        cargs_5: pair<MachineType, *mut Node>,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[cargs, cargs_4, cargs_5] as *const [pair<MachineType, *mut Node>; 3]
                    as *const pair<MachineType, *mut Node>,
                __size_: 3,
            },
        )
    }

    #[inline]
    pub unsafe fn CallCFunction_8071(
        this: *mut Self,
        function: *mut Node,
        return_type: __Cr_optional_15d95<MachineType>,
        cargs: pair<MachineType, *mut Node>,
        cargs_4: pair<MachineType, *mut Node>,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[cargs, cargs_4] as *const [pair<MachineType, *mut Node>; 2]
                    as *const pair<MachineType, *mut Node>,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn CallCFunction_pair_MachineType_Node_ptr(
        this: *mut Self,
        function: *mut Node,
        return_type: __Cr_optional_15d95<MachineType>,
        cargs: pair<MachineType, *mut Node>,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[cargs] as *const [pair<MachineType, *mut Node>; 1] as *const pair<MachineType, *mut Node>,
                __size_: 1,
            },
        )
    }

    #[inline]
    pub unsafe fn AddNode_TNode_Int32T(
        this: *mut Self,
        op: *const Operator,
        n1: *mut Node,
        args: TNode<Int32T>,
    ) -> *mut Node {
        let mut buffer: [*mut Node; 2] = [n1, args.to_Node_ptr()];
        Self::AddNode_i32(this, op, 1usize.wrapping_add(1) as i32, &raw mut buffer as *const *mut Node)
    }
}
