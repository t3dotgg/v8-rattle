// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/raw-machine-assembler.h

use crate::src::codegen::tnode::TNode_Int32T;
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::copies::lib::__optional::optional::optional_MachineType;
use crate::src::copies::lib::__utility::pair::pair_MachineType_Node_ptr;
use crate::src::copies::lib::initializer_list::initializer_list_pair_MachineType_Node_ptr;

impl RawMachineAssembler {
    // Call to a C function.
    #[inline]
    pub unsafe fn CallCFunction(this: *mut Self, function: *mut Node, return_type: optional_MachineType) -> *mut Node {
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
        return_type: optional_MachineType,
        cargs: pair_MachineType_Node_ptr,
        cargs_4: pair_MachineType_Node_ptr,
        cargs_5: pair_MachineType_Node_ptr,
        cargs_6: pair_MachineType_Node_ptr,
        cargs_7: pair_MachineType_Node_ptr,
        cargs_8: pair_MachineType_Node_ptr,
        cargs_9: pair_MachineType_Node_ptr,
        cargs_10: pair_MachineType_Node_ptr,
        cargs_11: pair_MachineType_Node_ptr,
        cargs_12: pair_MachineType_Node_ptr,
        cargs_13: pair_MachineType_Node_ptr,
        cargs_14: pair_MachineType_Node_ptr,
        cargs_15: pair_MachineType_Node_ptr,
        cargs_16: pair_MachineType_Node_ptr,
        cargs_17: pair_MachineType_Node_ptr,
        cargs_18: pair_MachineType_Node_ptr,
        cargs_19: pair_MachineType_Node_ptr,
        cargs_20: pair_MachineType_Node_ptr,
        cargs_21: pair_MachineType_Node_ptr,
        cargs_22: pair_MachineType_Node_ptr,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[
                    cargs, cargs_4, cargs_5, cargs_6, cargs_7, cargs_8, cargs_9, cargs_10, cargs_11, cargs_12,
                    cargs_13, cargs_14, cargs_15, cargs_16, cargs_17, cargs_18, cargs_19, cargs_20, cargs_21, cargs_22,
                ] as *const [pair_MachineType_Node_ptr; 20]
                    as *const pair_MachineType_Node_ptr,
                __size_: 20,
            },
        )
    }

    #[inline]
    pub unsafe fn CallCFunction_68f5(
        this: *mut Self,
        function: *mut Node,
        return_type: optional_MachineType,
        cargs: pair_MachineType_Node_ptr,
        cargs_4: pair_MachineType_Node_ptr,
        cargs_5: pair_MachineType_Node_ptr,
        cargs_6: pair_MachineType_Node_ptr,
        cargs_7: pair_MachineType_Node_ptr,
        cargs_8: pair_MachineType_Node_ptr,
        cargs_9: pair_MachineType_Node_ptr,
        cargs_10: pair_MachineType_Node_ptr,
        cargs_11: pair_MachineType_Node_ptr,
        cargs_12: pair_MachineType_Node_ptr,
        cargs_13: pair_MachineType_Node_ptr,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[
                    cargs, cargs_4, cargs_5, cargs_6, cargs_7, cargs_8, cargs_9, cargs_10, cargs_11, cargs_12, cargs_13,
                ] as *const [pair_MachineType_Node_ptr; 11]
                    as *const pair_MachineType_Node_ptr,
                __size_: 11,
            },
        )
    }

    #[inline]
    pub unsafe fn CallCFunction_487e(
        this: *mut Self,
        function: *mut Node,
        return_type: optional_MachineType,
        cargs: pair_MachineType_Node_ptr,
        cargs_4: pair_MachineType_Node_ptr,
        cargs_5: pair_MachineType_Node_ptr,
        cargs_6: pair_MachineType_Node_ptr,
        cargs_7: pair_MachineType_Node_ptr,
        cargs_8: pair_MachineType_Node_ptr,
        cargs_9: pair_MachineType_Node_ptr,
        cargs_10: pair_MachineType_Node_ptr,
        cargs_11: pair_MachineType_Node_ptr,
        cargs_12: pair_MachineType_Node_ptr,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[cargs, cargs_4, cargs_5, cargs_6, cargs_7, cargs_8, cargs_9, cargs_10, cargs_11, cargs_12]
                    as *const [pair_MachineType_Node_ptr; 10]
                    as *const pair_MachineType_Node_ptr,
                __size_: 10,
            },
        )
    }

    #[inline]
    pub unsafe fn CallCFunction_8824(
        this: *mut Self,
        function: *mut Node,
        return_type: optional_MachineType,
        cargs: pair_MachineType_Node_ptr,
        cargs_4: pair_MachineType_Node_ptr,
        cargs_5: pair_MachineType_Node_ptr,
        cargs_6: pair_MachineType_Node_ptr,
        cargs_7: pair_MachineType_Node_ptr,
        cargs_8: pair_MachineType_Node_ptr,
        cargs_9: pair_MachineType_Node_ptr,
        cargs_10: pair_MachineType_Node_ptr,
        cargs_11: pair_MachineType_Node_ptr,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[cargs, cargs_4, cargs_5, cargs_6, cargs_7, cargs_8, cargs_9, cargs_10, cargs_11]
                    as *const [pair_MachineType_Node_ptr; 9]
                    as *const pair_MachineType_Node_ptr,
                __size_: 9,
            },
        )
    }

    #[inline]
    pub unsafe fn CallCFunction_ba01(
        this: *mut Self,
        function: *mut Node,
        return_type: optional_MachineType,
        cargs: pair_MachineType_Node_ptr,
        cargs_4: pair_MachineType_Node_ptr,
        cargs_5: pair_MachineType_Node_ptr,
        cargs_6: pair_MachineType_Node_ptr,
        cargs_7: pair_MachineType_Node_ptr,
        cargs_8: pair_MachineType_Node_ptr,
        cargs_9: pair_MachineType_Node_ptr,
        cargs_10: pair_MachineType_Node_ptr,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[cargs, cargs_4, cargs_5, cargs_6, cargs_7, cargs_8, cargs_9, cargs_10]
                    as *const [pair_MachineType_Node_ptr; 8]
                    as *const pair_MachineType_Node_ptr,
                __size_: 8,
            },
        )
    }

    #[inline]
    pub unsafe fn CallCFunction_c18e(
        this: *mut Self,
        function: *mut Node,
        return_type: optional_MachineType,
        cargs: pair_MachineType_Node_ptr,
        cargs_4: pair_MachineType_Node_ptr,
        cargs_5: pair_MachineType_Node_ptr,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[cargs, cargs_4, cargs_5] as *const [pair_MachineType_Node_ptr; 3]
                    as *const pair_MachineType_Node_ptr,
                __size_: 3,
            },
        )
    }

    #[inline]
    pub unsafe fn CallCFunction_8071(
        this: *mut Self,
        function: *mut Node,
        return_type: optional_MachineType,
        cargs: pair_MachineType_Node_ptr,
        cargs_4: pair_MachineType_Node_ptr,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[cargs, cargs_4] as *const [pair_MachineType_Node_ptr; 2]
                    as *const pair_MachineType_Node_ptr,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn CallCFunction_pair_MachineType_Node_ptr(
        this: *mut Self,
        function: *mut Node,
        return_type: optional_MachineType,
        cargs: pair_MachineType_Node_ptr,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[cargs] as *const [pair_MachineType_Node_ptr; 1] as *const pair_MachineType_Node_ptr,
                __size_: 1,
            },
        )
    }

    #[inline]
    pub unsafe fn AddNode_TNode_Int32T(
        this: *mut Self,
        op: *const Operator,
        n1: *mut Node,
        args: TNode_Int32T,
    ) -> *mut Node {
        let mut buffer: [*mut Node; 2] = [n1, args.to_Node_ptr()];
        Self::AddNode_i32(this, op, 1usize.wrapping_add(1) as i32, &raw mut buffer as *const *mut Node)
    }
}
