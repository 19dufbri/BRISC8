module seven_segment_periph (
    input logic clock,
    input logic reset,

    input logic [7:0] bus_wdata,
    input logic bus_ctl_rw,
    input logic periph_sel,
    input logic [1:0] port_offset,

    output logic [7:0] bus_rdata,

    input logic [9:0] io_switch,
    output logic [23:0] io_seven_seg
);
    logic [9:0] io_switch_meta, io_switch_sync;

    always_ff @(negedge clock) begin
        io_switch_meta <= io_switch;
        io_switch_sync <= io_switch_meta;

        if (reset) begin
            io_seven_seg <= 24'h000000;
        end else if (periph_sel && !bus_ctl_rw) begin
            case (port_offset) 
                2'h0: io_seven_seg[7:0]   <= bus_wdata;
                2'h1: io_seven_seg[15:8]  <= bus_wdata;
                2'h2: io_seven_seg[23:16] <= bus_wdata;
                default: ;
            endcase
        end

        case (port_offset) 
            2'h0: bus_rdata <= { io_switch_sync[7:0] };
            2'h1: bus_rdata <= { 6'h00, io_switch_sync[9:8] };
            default: bus_rdata <= 8'h00;
        endcase
    end
endmodule