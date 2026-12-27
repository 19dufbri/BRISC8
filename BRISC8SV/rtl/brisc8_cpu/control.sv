module control
    import brisc8_pkg::*;
(
    input logic [7:0] main_bus,
    input logic clock,
    input logic reset,
    input logic halt,
    output bus_src_t ctl_bus_src,

    output logic ctl_pc_inc,
    output logic ctl_write_en,
    output logic ctl_swap_en,
    output logic ctl_skl,
    output logic ctl_address_select,

    output logic ctl_operation_sel,
    output logic ctl_load_immediate,
    output logic ctl_immediate_hilo,


    output logic [3:0] ctl_immediate,
    output logic [1:0] ctl_a_select,
    output logic [1:0] ctl_b_select,

    output logic bus_ctl_rw,
    output logic bus_ctl_io
);
    logic [7:0] instruction;
    logic phase;

    logic [3:0] opcode;

    // Rising edge: load the instruction
    always_ff @(posedge clock) begin
        if (reset || halt) begin
            phase      <= 1'b0;
        end else begin
            phase <= !phase;
        end

        if (!phase && !halt) begin
            instruction <= main_bus;
        end
    end

    always_comb begin
        opcode = instruction[7:4];
        ctl_a_select = instruction[3:2];
        ctl_b_select = instruction[1:0];
        ctl_immediate = { instruction[5:4], instruction[1:0] };

        ctl_load_immediate = ~instruction[7];
        ctl_immediate_hilo = instruction[6];
        ctl_operation_sel = instruction[4];

        ctl_pc_inc = 0;
        ctl_write_en = 0;
        ctl_swap_en = 0;
        ctl_address_select = 0;
        ctl_skl = 0;
        ctl_bus_src = SRC_BUS;

        bus_ctl_rw = 1;
        bus_ctl_io = 0;

        case (phase)
            'b0: begin
                // Fetch phase
                ctl_pc_inc = ~reset;
            end
            'b1: begin
                // Decode phase
                case (opcode) inside
                    4'b0???: begin
                        // LI[L|H]
                        ctl_write_en = 1;
                        ctl_bus_src = SRC_ALU;
                    end
                    4'b100?: begin
                        // ADD/NAND
                        ctl_write_en = 1;
                        ctl_bus_src = SRC_ALU;
                    end
                    4'b1010: begin
                        // IOR
                        ctl_write_en = 1;
                        ctl_address_select = 1;
                        bus_ctl_io = 1;
                    end
                    4'b1011: begin
                        // IOW
                        ctl_address_select = 1;
                        bus_ctl_rw = 0;
                        bus_ctl_io = 1;
                    end
                    4'b1100: begin
                        // LOA
                        ctl_write_en = 1;
                        ctl_address_select = 1;
                    end
                    4'b1101: begin
                        // STO
                        ctl_address_select = 1;
                        bus_ctl_rw = 0;
                    end
                    4'b1110: begin
                        // SKL
                        ctl_skl = 1;
                    end
                    4'b1111: begin
                        // SWP
                        ctl_swap_en = 1;
                    end
                endcase
            end
        endcase
    end
endmodule
