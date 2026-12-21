module register_file_tb(
    input logic [7:0] main_bus,
    input logic reset,
    input logic clock,

    input logic [1:0] ctl_a_select,
    input logic [1:0] ctl_b_select,
    input logic ctl_write_en,
    input logic ctl_swap_en,
    input logic ctl_address_select,
    input logic ctl_inc_pc,
    input logic ctl_skl,

    input logic alu_a_lt_b,

    output logic [7:0] reg_a,
    output logic [7:0] reg_b,
    output logic [7:0] reg_address,

    output logic [7:0] dbg_reg_state_0,
    output logic [7:0] dbg_reg_state_1,
    output logic [7:0] dbg_reg_state_2,
    output logic [7:0] dbg_reg_state_3
);
    register_file regs (
        .main_bus (main_bus),
        .reset (reset),
        .clock (clock),

        .ctl_a_select (ctl_a_select),
        .ctl_b_select (ctl_b_select),
        .ctl_write_en (ctl_write_en),
        .ctl_swap_en (ctl_swap_en),
        .ctl_address_select (ctl_address_select),
        .ctl_inc_pc (ctl_inc_pc),
        .ctl_skl (ctl_skl),

        .alu_a_lt_b (alu_a_lt_b),

        .reg_a (reg_a),
        .reg_b (reg_b),
        .reg_address (reg_address)
    );

    assign dbg_reg_state_0 = regs.data_out_decode[0];
    assign dbg_reg_state_1 = regs.data_out_decode[1];
    assign dbg_reg_state_2 = regs.data_out_decode[2];
    assign dbg_reg_state_3 = regs.data_out_decode[3];
endmodule
