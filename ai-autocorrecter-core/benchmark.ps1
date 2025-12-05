# Benchmarking Script for AI Autocorrector
# Compares performance with cppcheck and clang-tidy

Write-Host "🔬 AI Autocorrector Benchmarking Suite" -ForegroundColor Cyan
Write-Host "=====================================" -ForegroundColor Cyan
Write-Host ""

$examples = Get-ChildItem -Path "examples/*.c" | Where-Object { $_.Name -ne "07_clean_code.c" }

Write-Host "📋 Test Files: $($examples.Count)" -ForegroundColor Yellow
Write-Host ""

# Results storage
$results = @()

foreach ($file in $examples) {
    Write-Host "Testing: $($file.Name)" -ForegroundColor Green
    
    # Cppcheck benchmark
    $cppcheckTime = Measure-Command {
        cppcheck $file.FullName 2>&1 | Out-Null
    }
    
    Write-Host "  ├─ cppcheck: $([math]::Round($cppcheckTime.TotalMilliseconds, 2)) ms" -ForegroundColor Gray
    
    # Our tool (when implemented)
    $ourToolTime = Measure-Command {
        cargo run --quiet -- $file.FullName 2>&1 | Out-Null
    }
    
    Write-Host "  └─ autocorrect: $([math]::Round($ourToolTime.TotalMilliseconds, 2)) ms" -ForegroundColor Gray
    Write-Host ""
    
    $results += [PSCustomObject]@{
        File = $file.Name
        CppcheckMs = [math]::Round($cppcheckTime.TotalMilliseconds, 2)
        AutocorrectMs = [math]::Round($ourToolTime.TotalMilliseconds, 2)
    }
}

Write-Host "📊 Summary" -ForegroundColor Cyan
Write-Host "==========" -ForegroundColor Cyan
$results | Format-Table -AutoSize

$avgCppcheck = ($results | Measure-Object -Property CppcheckMs -Average).Average
$avgOurTool = ($results | Measure-Object -Property AutocorrectMs -Average).Average

Write-Host ""
Write-Host "Average Performance:" -ForegroundColor Yellow
Write-Host "  cppcheck:     $([math]::Round($avgCppcheck, 2)) ms" -ForegroundColor Gray
Write-Host "  autocorrect:  $([math]::Round($avgOurTool, 2)) ms" -ForegroundColor Gray

if ($avgOurTool -lt $avgCppcheck) {
    $improvement = [math]::Round((($avgCppcheck - $avgOurTool) / $avgCppcheck) * 100, 1)
    Write-Host "  ✅ ${improvement}% faster!" -ForegroundColor Green
} else {
    Write-Host "  ⚠️  Slower (needs optimization)" -ForegroundColor Yellow
}
