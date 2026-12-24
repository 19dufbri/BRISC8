module brisc8_cpu_tb (
    input logic clock,
    input logic reset,
    input logic [7:0] data_bus_in,

    output logic [7:0] data_bus_out,
    output logic [7:0] address_out,
    output logic bus_ctl_rw,
    output logic bus_ctl_io,

    output logic dbg_phase,
    output logic [7:0] dbg_instruction,
    output logic dbg_ctl_pc_inc,
    output logic [7:0] dbg_reg_state_0,
    output logic [7:0] dbg_reg_state_1,
    output logic [7:0] dbg_reg_state_2,
    output logic [7:0] dbg_reg_state_3

);
    brisc8_cpu cpu (
        .clock(clock),
        .reset(reset),
        .data_bus_in(data_bus_in),
        .data_bus_out(data_bus_out),
        .address_out(address_out),
        .bus_ctl_rw(bus_ctl_rw),
        .bus_ctl_io(bus_ctl_io)
    );

    assign dbg_phase = cpu.control.phase;
    assign dbg_instruction = cpu.control.instruction;
    assign dbg_ctl_pc_inc = cpu.control.ctl_pc_inc;
    assign dbg_reg_state_0 = cpu.regs.data_out_decode[0];
    assign dbg_reg_state_1 = cpu.regs.data_out_decode[1];
    assign dbg_reg_state_2 = cpu.regs.data_out_decode[2];
    assign dbg_reg_state_3 = cpu.regs.data_out_decode[3];
endmodule
