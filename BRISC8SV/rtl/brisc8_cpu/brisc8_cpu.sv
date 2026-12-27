module brisc8_cpu 
    import brisc8_pkg::*;
(
    input logic clock,
    input logic reset,
    input logic halt,
    input logic [7:0] bus_rdata,

    output logic [7:0] bus_wdata,
    output logic [7:0] bus_addr,
    output logic bus_ctl_rw,
    output logic bus_ctl_io
);
    bus_src_t ctl_bus_src;
    logic [7:0] main_bus;
    logic [7:0] reg_a_bus;
    logic [7:0] reg_b_bus;
    logic [7:0] alu_data_out;

    logic [1:0] ctl_a_select;
    logic [1:0] ctl_b_select;
    logic [3:0] ctl_immediate;

    logic ctl_pc_inc, ctl_write_en, ctl_swap_en, ctl_address_select;
    logic ctl_operation_sel, ctl_load_immediate, ctl_immediate_hilo;
    logic ctl_skl;

    logic alu_a_lt_b;

    always_comb begin
        bus_wdata = reg_a_bus;

        case (ctl_bus_src)
            SRC_BUS: main_bus = bus_rdata;
            SRC_ALU: main_bus = alu_data_out;
            default: main_bus = 8'h00;
        endcase
    end

    register_file regs (
        .main_bus (main_bus),
        .reset (reset),
        .clock (clock),

        .alu_a_lt_b (alu_a_lt_b),

        .ctl_a_select (ctl_a_select),
        .ctl_b_select (ctl_b_select),
        .ctl_write_en (ctl_write_en),
        .ctl_swap_en (ctl_swap_en),
        .ctl_address_select (ctl_address_select),
        .ctl_inc_pc (ctl_pc_inc),
        .ctl_skl (ctl_skl),

        .reg_a (reg_a_bus),
        .reg_b (reg_b_bus),
        .reg_address (bus_addr)
    );

    alu alu (
        .reg_a_input (reg_a_bus),
        .reg_b_input (reg_b_bus),

        .ctl_immediate (ctl_immediate),
        .ctl_load_immediate (ctl_load_immediate),
        .ctl_immediate_hilo (ctl_immediate_hilo),
        .ctl_operation_type (ctl_operation_sel),

        .alu_data_out (alu_data_out),
        .alu_a_lt_b (alu_a_lt_b)
    );
    
    control control (
        .main_bus (main_bus), 
        .clock (clock), 
        .reset (reset),
        .halt(halt),

        .ctl_bus_src (ctl_bus_src),
        .ctl_pc_inc (ctl_pc_inc),
        .ctl_write_en (ctl_write_en),
        .ctl_swap_en (ctl_swap_en),
        .ctl_address_select (ctl_address_select),
        .ctl_operation_sel (ctl_operation_sel),
        .ctl_load_immediate (ctl_load_immediate),
        .ctl_immediate_hilo (ctl_immediate_hilo),
        .ctl_skl (ctl_skl),

        .ctl_immediate (ctl_immediate),
        .ctl_a_select (ctl_a_select),
        .ctl_b_select (ctl_b_select),

        .bus_ctl_rw (bus_ctl_rw),
        .bus_ctl_io (bus_ctl_io)
    );
endmodule
