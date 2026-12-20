// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/escape-analysis.cc, src/compiler/escape-analysis.h
// What libv8.so has in another form than src/compiler/escape_analysis.rs, or alone.

use super::*;
use crate::lib::functional::__policy_func;

/// {EffectGraphReducer} reduces up to a fixed point. It distinguishes changes to
/// the effect output of a node from changes to the value output to reduce the
/// number of revisitations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EffectGraphReducer {
    pub num_states: u8,
    pub graph: *mut TFGraph,
    pub state: NodeMarker<EffectGraphReducerState>,
    pub revisit: ZoneStack<*mut Node>,
    pub stack: ZoneStack<EffectGraphReducerNodeState>,
    pub reduce:
        function_5<__policy_func<unsafe fn(*const __policy_storage, *mut Node, *mut EffectGraphReducerReduction)>>,
    pub tick_counter: *mut TickCounter,
}

impl EffectGraphReducer {
    pub unsafe fn construct(
        this: *mut Self,
        graph: *mut TFGraph,
        reduce: *mut function_5<
            __policy_func<unsafe fn(*const __policy_storage, *mut Node, *mut EffectGraphReducerReduction)>,
        >,
        tick_counter: *mut TickCounter,
        zone: *mut Zone,
    ) {
        (*this).num_states = (EffectGraphReducerState::Visited as u8).wrapping_add(1);
        (*this).graph = graph;
        NodeMarker::construct(&raw mut (*this).state, graph, (*this).num_states as u32);
        (*this).revisit = ZoneStack::new(zone);
        (*this).stack = ZoneStack::new(zone);
        (*this).reduce = function_5::new_move(reduce);
        (*this).tick_counter = tick_counter;
    }
}

impl EscapeAnalysis {
    pub unsafe fn construct(this: *mut Self, jsgraph: *mut JSGraph, tick_counter: *mut TickCounter, zone: *mut Zone) {
        {
            rt::temp!(
                t,
                function_5<
                    __policy_func<unsafe fn(*const __policy_storage, *mut Node, *mut EffectGraphReducerReduction)>,
                >
            );
            EffectGraphReducer::construct(
                this as *mut EffectGraphReducer,
                MachineGraph::graph(jsgraph as *const MachineGraph),
                {
                    function_5::<
                        __policy_func<unsafe fn(*const __policy_storage, *mut Node, *mut EffectGraphReducerReduction)>,
                    >::construct(t.p(), EscapeAnalysisClosure { this_: this });
                    t.live()
                },
                tick_counter,
                zone,
            );
        }
        (*this).tracker = Zone::make_escape_analysis_tracker(zone, jsgraph, this as *mut EffectGraphReducer, zone);
        (*this).jsgraph = jsgraph;
    }
}
