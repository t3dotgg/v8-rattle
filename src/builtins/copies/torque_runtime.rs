// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/torque-runtime.cc, src/builtins/torque-runtime.h

use crate::lib::functional::function_2;
use crate::src::builtins::builtins::{Builtins, example_builtin_for_torque_function_pointer_type};
use crate::src::builtins::torque_runtime::{
    As, CallBuiltinPointer_Lambda, CallBuiltinVoid_Lambda, CallBuiltin_Lambda, CallRuntime_Lambda, LazyFunction,
    LazyNode, TailCallBuiltin_Lambda, TailCallRuntime_Lambda,
};
use crate::src::codegen::tnode::TNode;
use crate::src::compiler::code_assembler::CodeAssembler;
use crate::src::compiler::node::Node;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::runtime::runtime::FunctionId;

impl LazyFunction<Smi> {
    #[inline]
    pub unsafe fn new(function: *mut function_2<TNode<Smi>>) -> Self {
        Self {
            base: LazyNode { run: Some(Self::Run) },
            function_: function_2::<TNode<Smi>>::new_move(function),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(self_: *const LazyNode) -> *mut Node {
        function_2::<TNode<Smi>>::call(&raw const (*(self_ as *const Self)).function_).to_node_ptr()
    }
}

impl LazyFunction<UnionHeapNumberBigInt> {
    #[inline]
    pub unsafe fn new(function: *mut function_2<TNode<UnionHeapNumberBigInt>>) -> Self {
        Self {
            base: LazyNode { run: Some(Self::Run) },
            function_: function_2::<TNode<UnionHeapNumberBigInt>>::new_move(function),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(self_: *const LazyNode) -> *mut Node {
        function_2::<TNode<UnionHeapNumberBigInt>>::call(&raw const (*(self_ as *const Self)).function_).to_node_ptr()
    }
}

pub unsafe fn Mask_u32(shift: isize, size: isize) -> u32 {
    (1usize.wrapping_shl(size as u32).wrapping_sub(1) as u32).wrapping_shl(shift as u32)
}

pub unsafe fn Mask_usize(shift: isize, size: isize) -> usize {
    1usize.wrapping_shl(size as u32).wrapping_sub(1).wrapping_shl(shift as u32)
}

impl CallBuiltin_Lambda {
    #[inline]
    pub unsafe fn call_TNode_Object_2f2f(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_object_object_object(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_fb25(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_object_object_object_2(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_0519(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_object_object_builtin(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_0cf5(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_object_builtin(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_1791(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_t_node_t_node_object::<Object, Object, Object, Object>(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_0b74(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_t_node_t_node::<Object, Object, Object, Object, Object, Object>(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_c6fc(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_t_node_builtin::<Object, Object, Object, Object, Object>(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_f3fb(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_t_node_object::<Object, Object, Object, Object>(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_a563(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin::<Object, Object, Object>(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_TNode_Object(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_object::<Object>(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object(this: *const Self, args: TNode<Object>) -> *mut Node {
        CodeAssembler::call_builtin_2((*this).function as *mut CodeAssembler, (*this).builtin, args).to_node_ptr()
    }
}

impl CallBuiltinVoid_Lambda {
    #[inline]
    pub unsafe fn call_TNode_Object_e1ea(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
    ) {
        CodeAssembler::call_builtin_void_object_object_object(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_fe80(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) {
        CodeAssembler::call_builtin_void_object_object_object_2(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_951a(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) {
        CodeAssembler::call_builtin_void_object_object_builtin(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_cb03(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) {
        CodeAssembler::call_builtin_void_object_object_object_3(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_8647(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) {
        CodeAssembler::call_builtin_void_object_object_object_4(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_609f(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) {
        CodeAssembler::call_builtin_void_object_object_object_5(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_e3c8(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) {
        CodeAssembler::call_builtin_void_object_builtin(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_ad9b(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) {
        CodeAssembler::call_builtin_void_object_object(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_09cc(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) {
        CodeAssembler::call_builtin_void_builtin(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_TNode_Object(this: *const Self, args: TNode<Object>, args_2: TNode<Object>) {
        CodeAssembler::call_builtin_void_object((*this).function as *mut CodeAssembler, (*this).builtin, args, args_2);
    }

    #[inline]
    pub unsafe fn call_TNode_Object(this: *const Self, args: TNode<Object>) {
        CodeAssembler::call_builtin_void((*this).function as *mut CodeAssembler, (*this).builtin, args);
    }
}

impl TailCallBuiltin_Lambda {
    #[inline]
    pub unsafe fn call_TNode_Object_631e(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
    ) {
        CodeAssembler::tail_call_builtin_object_object_object(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_b861(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) {
        CodeAssembler::tail_call_builtin_object_object_object_2(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_6b22(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) {
        CodeAssembler::tail_call_builtin_object_object_builtin(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_b4c0(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) {
        CodeAssembler::tail_call_builtin_object_builtin(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_91c1(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) {
        CodeAssembler::tail_call_builtin_t_node_builtin::<Object, Object, Object, Object, Object>(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_8006(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) {
        CodeAssembler::tail_call_builtin_t_node_object::<Object, Object, Object, Object, Object>(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_2c2f(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) {
        CodeAssembler::tail_call_builtin::<Object, Object, Object, Object>(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_b3b8(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) {
        CodeAssembler::tail_call_builtin_t_node_t_node::<Object, Object, Object>(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_7c7a(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) {
        CodeAssembler::tail_call_builtin_builtin::<Object, Object>(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_TNode_Object(this: *const Self, args: TNode<Object>, args_2: TNode<Object>) {
        CodeAssembler::tail_call_builtin_object::<Object>(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object(this: *const Self, args: TNode<Object>) {
        CodeAssembler::tail_call_builtin_2((*this).function as *mut CodeAssembler, (*this).builtin, args);
    }
}

impl CallBuiltinPointer_Lambda {
    #[inline]
    pub unsafe fn call_TNode_Object_3d74(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_pointer_object_object_object(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                (*this).type_ as usize,
            )),
            As::<Smi>((*this).target),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_5c32(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_pointer_object_object_object_2(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                (*this).type_ as usize,
            )),
            As::<Smi>((*this).target),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_8d3b(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_pointer_object_object_object_3(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                (*this).type_ as usize,
            )),
            As::<Smi>((*this).target),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_f7f9(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_pointer_object_object_call_interface_descriptor(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                (*this).type_ as usize,
            )),
            As::<Smi>((*this).target),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_1f3f(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_pointer_object_object_smi(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                (*this).type_ as usize,
            )),
            As::<Smi>((*this).target),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_7c19(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_pointer_object_call_interface_descriptor(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                (*this).type_ as usize,
            )),
            As::<Smi>((*this).target),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_1918(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_pointer_object_smi(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                (*this).type_ as usize,
            )),
            As::<Smi>((*this).target),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_3f7e(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_pointer_call_interface_descriptor(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                (*this).type_ as usize,
            )),
            As::<Smi>((*this).target),
            args,
            args_2,
            args_3,
            args_4,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_ce2f(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_pointer_smi(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                (*this).type_ as usize,
            )),
            As::<Smi>((*this).target),
            args,
            args_2,
            args_3,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_TNode_Object(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_pointer_object(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                (*this).type_ as usize,
            )),
            As::<Smi>((*this).target),
            args,
            args_2,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object(this: *const Self, args: TNode<Object>) -> *mut Node {
        CodeAssembler::call_builtin_pointer(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                (*this).type_ as usize,
            )),
            As::<Smi>((*this).target),
            args,
        )
        .to_node_ptr()
    }
}

impl CallRuntime_Lambda {
    #[inline]
    pub unsafe fn call_TNode_Object_1d1b(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_runtime_object_object_object(
            (*this).function as *mut CodeAssembler,
            FunctionId::function_id((*this).id as i32),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_b936(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_runtime_object_object_object_2(
            (*this).function as *mut CodeAssembler,
            FunctionId::function_id((*this).id as i32),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_fb3c(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_runtime_function_id_4(
            (*this).function as *mut CodeAssembler,
            FunctionId::function_id((*this).id as i32),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_d9aa(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_runtime_object_object_object_3(
            (*this).function as *mut CodeAssembler,
            FunctionId::function_id((*this).id as i32),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_b84e(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_runtime_object_object_function_id(
            (*this).function as *mut CodeAssembler,
            FunctionId::function_id((*this).id as i32),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_e7a5(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_runtime_object_object_object_4(
            (*this).function as *mut CodeAssembler,
            FunctionId::function_id((*this).id as i32),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_24cc(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_runtime_object_function_id_object(
            (*this).function as *mut CodeAssembler,
            FunctionId::function_id((*this).id as i32),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_c94e(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_runtime_object_object_2(
            (*this).function as *mut CodeAssembler,
            FunctionId::function_id((*this).id as i32),
            args,
            args_2,
            args_3,
            args_4,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_af4a(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_runtime_function_id_3::<Object>(
            (*this).function as *mut CodeAssembler,
            FunctionId::function_id((*this).id as i32),
            args,
            args_2,
            args_3,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_TNode_Object(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_runtime_object_function_id_2::<Object>(
            (*this).function as *mut CodeAssembler,
            FunctionId::function_id((*this).id as i32),
            args,
            args_2,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object(this: *const Self, args: TNode<Object>) -> *mut Node {
        CodeAssembler::call_runtime::<Object>(
            (*this).function as *mut CodeAssembler,
            FunctionId::function_id((*this).id as i32),
            args,
        )
        .to_node_ptr()
    }
}

impl TailCallRuntime_Lambda {
    #[inline]
    pub unsafe fn call_TNode_Object_83bf(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
    ) {
        CodeAssembler::tail_call_runtime_object_object_object(
            (*this).function as *mut CodeAssembler,
            FunctionId::function_id((*this).id as i32),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_543c(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) {
        CodeAssembler::tail_call_runtime_function_id(
            (*this).function as *mut CodeAssembler,
            FunctionId::function_id((*this).id as i32),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_1e51(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) {
        CodeAssembler::tail_call_runtime_object_function_id_3(
            (*this).function as *mut CodeAssembler,
            FunctionId::function_id((*this).id as i32),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_c9ba(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) {
        CodeAssembler::tail_call_runtime_object_object_function_id(
            (*this).function as *mut CodeAssembler,
            FunctionId::function_id((*this).id as i32),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_c88c(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) {
        CodeAssembler::tail_call_runtime_object_object_object_2(
            (*this).function as *mut CodeAssembler,
            FunctionId::function_id((*this).id as i32),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_ba01(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) {
        CodeAssembler::tail_call_runtime_object_object_object_3(
            (*this).function as *mut CodeAssembler,
            FunctionId::function_id((*this).id as i32),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_309c(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) {
        CodeAssembler::tail_call_runtime_object_object_object_4(
            (*this).function as *mut CodeAssembler,
            FunctionId::function_id((*this).id as i32),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_2f5b(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) {
        CodeAssembler::tail_call_runtime_object_object(
            (*this).function as *mut CodeAssembler,
            FunctionId::function_id((*this).id as i32),
            args,
            args_2,
            args_3,
            args_4,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_a162(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) {
        CodeAssembler::tail_call_runtime_function_id_object(
            (*this).function as *mut CodeAssembler,
            FunctionId::function_id((*this).id as i32),
            args,
            args_2,
            args_3,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_TNode_Object(this: *const Self, args: TNode<Object>, args_2: TNode<Object>) {
        CodeAssembler::tail_call_runtime_object_function_id_2(
            (*this).function as *mut CodeAssembler,
            FunctionId::function_id((*this).id as i32),
            args,
            args_2,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object(this: *const Self, args: TNode<Object>) {
        CodeAssembler::tail_call_runtime_2(
            (*this).function as *mut CodeAssembler,
            FunctionId::function_id((*this).id as i32),
            args,
        );
    }
}
