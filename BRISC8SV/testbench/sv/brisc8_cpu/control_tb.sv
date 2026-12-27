module control_tb
    import brisc8_pkg::*;
(
    input logic [7:0] main_bus,
    input logic clock,
    input logic reset,
    input logic halt,

    output logic ctl_pc_inc,
    output logic ctl_write_en,
    output logic ctl_swap_en,
    output logic ctl_address_select,

    output logic ctl_operation_sel,
    output logic ctl_load_immediate,
    output logic ctl_immediate_hilo,

    output logic ctl_skl,

    output logic [3:0] ctl_immediate,
    output logic [1:0] ctl_a_select,
    output logic [1:0] ctl_b_select,

    output logic bus_ctl_rw,
    output logic bus_ctl_io,

    output logic dbg_phase,
    output logic [7:0]dbg_instruction,
    output logic dbg_ctl_bus_src
);
    bus_src_t ctl_bus_src;

    assign dbg_ctl_bus_src = ctl_bus_src;

    control control_inner (
        .main_bus (main_bus),
        .clock(clock),
        .reset(reset),
        .halt(halt),

        .ctl_bus_src(ctl_bus_src),

        .ctl_pc_inc(ctl_pc_inc),
        .ctl_write_en(ctl_write_en),
        .ctl_swap_en(ctl_swap_en),
        .ctl_address_select(ctl_address_select),

        .ctl_operation_sel(ctl_operation_sel),
        .ctl_load_immediate(ctl_load_immediate),
        .ctl_immediate_hilo(ctl_immediate_hilo),

        .ctl_skl(ctl_skl),

        .ctl_immediate(ctl_immediate),
        .ctl_a_select(ctl_a_select),
        .ctl_b_select(ctl_b_select),

        .bus_ctl_rw(bus_ctl_rw),
        .bus_ctl_io(bus_ctl_io)
    );
    assign dbg_phase = control_inner.phase;
    assign dbg_instruction = control_inner.instruction;
endmodule
