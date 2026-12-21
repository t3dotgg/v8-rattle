// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/define-assembler-macros.inc

use rt::{Place as _, Ptr, Text as _};

macro_rules! goto {
    ($this:expr, $label:expr, $a:expr, $t:ty, $t_2:ty) => {
        $this.asm().cast::<u8>().add(size_of::<crate::src::compiler::turboshaft::assembler::AssemblerData>()).cast::<$t>().control_flow_helper_goto($label, Ptr::to(&mut crate::lib::tuple::TupleConstOrV::<$t_2>::new($a)))
    };
    ($this:expr, $label:expr, $a:expr, $t:ty) => {
        $this.asm().cast::<u8>().add(size_of::<crate::src::compiler::turboshaft::assembler::AssemblerData>()).cast::<$t>().control_flow_helper_goto($label, Ptr::to(&mut crate::lib::tuple::TupleV::from_value($a)))
    };
    ($this:expr, $label:expr, $a:expr) => {
        <Self as crate::src::compiler::turboshaft::assembler::Asm_2<T>>::asm($this).cast::<u8>().add(size_of::<crate::src::compiler::turboshaft::assembler::AssemblerData>()).cast::<crate::src::compiler::turboshaft::assembler::AssemblerOpInterface<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitter<crate::src::compiler::turboshaft::assembler::StackBottom<T, U>>>>>().control_flow_helper_goto::<crate::src::compiler::turboshaft::index::Word32, crate::lib::tuple::TupleConstOrV<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word32, u32>>>($label, Ptr::to(&mut crate::lib::tuple::TupleConstOrV::<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word32, u32>>::new($a)))
    };
    ($this:expr, $label:expr) => {
        <Self as crate::src::compiler::turboshaft::wasm_lowering_reducer::Asm<T>>::asm($this).cast::<u8>().add(size_of::<crate::src::compiler::turboshaft::assembler::AssemblerData>()).cast::<crate::src::compiler::turboshaft::assembler::AssemblerOpInterface<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitter<crate::src::compiler::turboshaft::assembler::StackBottom<T, U>>>>>().control_flow_helper_goto_label($label, rt::zeroed!(crate::lib::tuple::tuple_0))
    };
}
pub(crate) use goto;

macro_rules! goto_2 {
    ($this:expr, $label:expr, $a:expr, $t:ty) => {
        $this
            .asm()
            .cast::<u8>()
            .add(size_of::<crate::src::compiler::turboshaft::assembler::AssemblerData>())
            .cast::<$t>()
            .control_flow_helper_goto($label, Ptr::to(&mut crate::lib::tuple::TupleWord64::new($a)))
    };
    ($this:expr, $label:expr, $a:expr) => {
        $this
            .asm()
            .cast::<u8>()
            .add(size_of::<crate::src::compiler::turboshaft::assembler::AssemblerData>())
            .cast::<crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceMachineLoweringReducer>()
            .control_flow_helper_goto(
                $label,
                Ptr::to(&mut crate::lib::tuple::TupleV::<
                    crate::src::compiler::turboshaft::index::V<crate::src::objects::union::Number>,
                >::from_value_2::<_, crate::src::objects::heap_number::HeapNumber>($a)),
            )
    };
    ($this:expr, $label:expr, $a:expr, $t:ty, $t_2:ty) => {
        $this
            .asm()
            .cast::<u8>()
            .add(size_of::<crate::src::compiler::turboshaft::assembler::AssemblerData>())
            .cast::<$t>()
            .control_flow_helper_goto_2::<_, _, _, Ptr<crate::lib::tuple::TupleWord64>, crate::lib::tuple::TupleV<
                crate::src::compiler::turboshaft::index::V<crate::src::compiler::turboshaft::index::Word64>,
            >, crate::lib::tuple::TupleWord64, $t_2>(
                $label, Ptr::to(&mut crate::lib::tuple::TupleWord64::new($a))
            )
    };
}
pub(crate) use goto_2;

macro_rules! goto_3 {
    ($this:expr, $label:expr, $t:ty) => {
        $this
            .asm()
            .cast::<u8>()
            .add(size_of::<crate::src::compiler::turboshaft::assembler::AssemblerData>())
            .cast::<$t>()
            .control_flow_helper_goto_label($label, rt::zeroed!(crate::lib::tuple::tuple_0))
    };
}
pub(crate) use goto_3;

macro_rules! goto_4 {
    ($this:expr, $label:expr, $a:expr, $t:ty) => {
        $this.asm().cast::<u8>().add(size_of::<crate::src::compiler::turboshaft::assembler::AssemblerData>()).cast::<$t>().control_flow_helper_goto($label, Ptr::to(&mut crate::lib::tuple::TupleConstOrV::<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word32, u32>>::from_i32($a)))
    };
    ($this:expr, $label:expr, $a:expr) => {
        $this.asm().cast::<u8>().add(size_of::<crate::src::compiler::turboshaft::assembler::AssemblerData>()).cast::<crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>().control_flow_helper_goto($label, Ptr::to(&mut crate::lib::tuple::TupleV::<crate::src::compiler::turboshaft::index::V<crate::src::objects::union::Number>>::from_value_2::<_, crate::src::objects::heap_number::HeapNumber>($a)))
    };
}
pub(crate) use goto_4;

macro_rules! goto_5 {
    ($this:expr, $label:expr, $a:expr, $t:ty) => {
        $this
            .asm()
            .cast::<u8>()
            .add(size_of::<crate::src::compiler::turboshaft::assembler::AssemblerData>())
            .cast::<$t>()
            .control_flow_helper_goto($label, Ptr::to(&mut crate::lib::tuple::TupleSmiConstOrV::new($a)))
    };
    ($this:expr, $label:expr, $a:expr) => {
        $this
            .asm()
            .cast::<u8>()
            .add(size_of::<crate::src::compiler::turboshaft::assembler::AssemblerData>())
            .cast::<crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceBytecodeHandlerReducer>()
            .control_flow_helper_goto(
                $label,
                Ptr::to(&mut crate::lib::tuple::TupleV::<
                    crate::src::compiler::turboshaft::index::V<crate::src::objects::union::Number>,
                >::from_value_2::<_, crate::src::objects::heap_number::HeapNumber>($a)),
            )
    };
}
pub(crate) use goto_5;

macro_rules! goto_6 {
    ($this:expr, $label:expr, $t:ty) => {
        $this.asm().cast::<u8>().add(size_of::<crate::src::compiler::turboshaft::assembler::AssemblerData>()).cast::<$t>().control_flow_helper_goto_2::<_, _, _, crate::lib::tuple::tuple_0, crate::lib::tuple::tuple_0, crate::lib::tuple::tuple_0, ()>($label, rt::zeroed!(crate::lib::tuple::tuple_0))
    };
}
pub(crate) use goto_6;

macro_rules! goto_if {
    ($this:expr, $cond:expr, $label:expr, $t:ty) => {
        $this
            .asm()
            .cast::<u8>()
            .add(size_of::<crate::src::compiler::turboshaft::assembler::AssemblerData>())
            .cast::<$t>()
            .control_flow_helper_goto_if_label($cond, $label, rt::zeroed!(crate::lib::tuple::tuple_0))
    };
    ($this:expr, $cond:expr, $label:expr) => {
        <Self as crate::src::compiler::turboshaft::wasm_lowering_reducer::Asm<T>>::asm($this)
            .cast::<u8>()
            .add(size_of::<crate::src::compiler::turboshaft::assembler::AssemblerData>())
            .cast::<crate::src::compiler::turboshaft::assembler::AssemblerOpInterface<
                crate::src::compiler::turboshaft::assembler::ReducerBase<
                    crate::src::compiler::turboshaft::assembler::GraphEmitter<
                        crate::src::compiler::turboshaft::assembler::StackBottom<T, U>,
                    >,
                >,
            >>()
            .control_flow_helper_goto_if_label($cond, $label, rt::zeroed!(crate::lib::tuple::tuple_0))
    };
}
pub(crate) use goto_if;

macro_rules! goto_if_2 {
    ($this:expr, $cond:expr, $label:expr, $a:expr, $t:ty) => {
        $this
            .asm()
            .cast::<u8>()
            .add(size_of::<crate::src::compiler::turboshaft::assembler::AssemblerData>())
            .cast::<$t>()
            .control_flow_helper_goto_if(
                $cond,
                $label,
                Ptr::to(&mut crate::lib::tuple::TupleConstOrV::<
                    crate::src::compiler::turboshaft::index::ConstOrV<
                        crate::src::compiler::turboshaft::index::Word32,
                        u32,
                    >,
                >::from_i32($a)),
            )
    };
    ($this:expr, $cond:expr, $label:expr, $a:expr, $t:ty, $t_2:ty) => {
        $this
            .asm()
            .cast::<u8>()
            .add(size_of::<crate::src::compiler::turboshaft::assembler::AssemblerData>())
            .cast::<$t>()
            .control_flow_helper_goto_if($cond, $label, Ptr::to(&mut crate::lib::tuple::TupleConstOrV::<$t_2>::new($a)))
    };
}
pub(crate) use goto_if_2;

macro_rules! goto_if_3 {
    ($this:expr, $cond:expr, $label:expr, $a:expr, $t:ty) => {
        $this
            .asm()
            .cast::<u8>()
            .add(size_of::<crate::src::compiler::turboshaft::assembler::AssemblerData>())
            .cast::<$t>()
            .control_flow_helper_goto_if($cond, $label, Ptr::to(&mut crate::lib::tuple::TupleV::from_value($a)))
    };
}
pub(crate) use goto_if_3;

macro_rules! goto_if_not {
    ($this:expr, $cond:expr, $label:expr, $t:ty) => {
        $this
            .asm()
            .cast::<u8>()
            .add(size_of::<crate::src::compiler::turboshaft::assembler::AssemblerData>())
            .cast::<$t>()
            .control_flow_helper_goto_if_not_label($cond, $label, rt::zeroed!(crate::lib::tuple::tuple_0))
    };
}
pub(crate) use goto_if_not;

macro_rules! goto_if_not_2 {
    ($this:expr, $cond:expr, $label:expr, $a:expr, $t:ty) => {
        $this
            .asm()
            .cast::<u8>()
            .add(size_of::<crate::src::compiler::turboshaft::assembler::AssemblerData>())
            .cast::<$t>()
            .control_flow_helper_goto_if_not(
                $cond,
                $label,
                Ptr::to(&mut crate::lib::tuple::TupleConstOrV::<
                    crate::src::compiler::turboshaft::index::ConstOrV<
                        crate::src::compiler::turboshaft::index::Word32,
                        u32,
                    >,
                >::from_i32($a)),
            )
    };
    ($this:expr, $cond:expr, $label:expr, $a:expr, $t:ty, $t_2:ty) => {
        $this
            .asm()
            .cast::<u8>()
            .add(size_of::<crate::src::compiler::turboshaft::assembler::AssemblerData>())
            .cast::<$t>()
            .control_flow_helper_goto_if_not(
                $cond,
                $label,
                Ptr::to(&mut crate::lib::tuple::TupleConstOrV::<$t_2>::new($a)),
            )
    };
}
pub(crate) use goto_if_not_2;

macro_rules! goto_if_not_3 {
    ($this:expr, $cond:expr, $label:expr, $a:expr, $t:ty) => {
        $this
            .asm()
            .cast::<u8>()
            .add(size_of::<crate::src::compiler::turboshaft::assembler::AssemblerData>())
            .cast::<$t>()
            .control_flow_helper_goto_if_not($cond, $label, Ptr::to(&mut crate::lib::tuple::TupleV::from_value($a)))
    };
}
pub(crate) use goto_if_not_3;
