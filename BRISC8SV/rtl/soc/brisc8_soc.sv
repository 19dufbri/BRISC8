module brisc8_soc(
    input logic clock,
    input logic reset,
    output logic halt,

    input logic [9:0] io_switch,
    output logic [23:0] io_seven_seg
);
    logic [7:0] bus_rdata, bus_wdata, bus_addr;
    logic bus_ctl_rw, bus_ctl_io;

    brisc8_cpu cpu (
        .clock(clock),
        .reset(reset),
        .halt(halt),
        .bus_rdata(bus_rdata),

        .bus_wdata(bus_wdata),
        .bus_addr(bus_addr),
        .bus_ctl_rw(bus_ctl_rw),
        .bus_ctl_io(bus_ctl_io)
    );

    logic [7:0] ram_rdata;
    ram ram (
        .bus_wdata(bus_wdata),
        .bus_addr(bus_addr),
        .clock(clock),
        .bus_ctl_rw(bus_ctl_rw | bus_ctl_io),
    
        .bus_rdata(ram_rdata)
    );

    logic sys_periph_select;
    logic [7:0] sys_periph_rdata;
    assign sys_periph_select = bus_ctl_io && (bus_addr == 'hFF);
    system_peripheral sys_periph (
        .clock(clock),
        .reset(reset),
        .bus_wdata(bus_wdata),
        .bus_addr(bus_addr),
        .bus_ctl_rw(bus_ctl_rw),
        .periph_select(sys_periph_select),
        .bus_rdata(sys_periph_rdata),
        .halt(halt)
    );

    logic seven_seg_periph_sel;
    logic [7:0] seven_seg_periph_rdata;
    assign seven_seg_periph_sel = bus_ctl_io && (bus_addr[7:2] == 6'b000100);
    seven_segment_periph seven_seg_periph (
        .clock(clock),
        .reset(reset),

        .bus_wdata(bus_wdata),
        .bus_ctl_rw(bus_ctl_rw),

        .periph_sel(seven_seg_periph_sel),
        .port_offset(bus_addr[1:0]),

        .bus_rdata(seven_seg_periph_rdata),

        .io_switch(io_switch),
        .io_seven_seg(io_seven_seg)
    );

    always_comb begin
        if (!bus_ctl_io)
            bus_rdata = ram_rdata;
        else if (sys_periph_select)
            bus_rdata = sys_periph_rdata;
        else if (seven_seg_periph_sel)
            bus_rdata = seven_seg_periph_rdata;
        else
            bus_rdata = 8'h00;
    end
endmodule
