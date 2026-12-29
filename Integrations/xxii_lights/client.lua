local health, hit = nil, 0
CreateThread(function()
    while true do
        Wait(125)
        local p = PlayerPedId()
        local now = GetGameTimer()
        local hp = GetEntityHealth(p)
        if health and hp < health then hit = now + 450 end
        health = hp
        local car = GetVehiclePedIsIn(p, false)
        local level = math.min(1, math.max(0, (hp-100)/math.max(1, GetEntityMaxHealth(p)-100)))
        local rgb = {math.floor(255*(1-level)),math.floor(220*level),42}
        if now < hit then
            level, rgb = 1, {255,0,0}
        elseif car ~= 0 then
            if IsVehicleSirenOn(car) then
                level, rgb = 1, now%700<350 and {255,0,0} or {0,35,255}
            else
                level=math.min(1,math.max(0,GetVehicleCurrentRpm(car)))
                rgb=level>0.8 and {255,25,10} or {30,150,255}
            end
        end
        SendNUIMessage({level=level,rgb=rgb})
    end
end)
