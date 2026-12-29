<?php

/*
 * The classes of the packages below upstream/ that the recorders use.
 */

declare(strict_types=1);

ini_set('display_errors', 'stderr');
date_default_timezone_set('UTC');
$upstream = dirname(__DIR__, 2) . '/upstream/';
require $upstream . 'symfony/deprecation-contracts/function.php';
spl_autoload_register(static function (string $class) use ($upstream): void {
    $roots = [
        'AsyncAws\\Core\\' => 'async-aws/core/src/',
        'AsyncAws\\SsoOidc\\' => 'async-aws/sso-oidc/src/',
        'AsyncAws\\Sso\\' => 'async-aws/sso/src/',
        'Symfony\\Component\\HttpClient\\' => 'symfony/http-client/',
        'Symfony\\Contracts\\HttpClient\\' => 'symfony/http-client-contracts/',
        'Symfony\\Contracts\\Service\\' => 'symfony/service-contracts/',
        'Psr\\Log\\' => 'psr/log/src/',
    ];
    foreach ($roots as $prefix => $directory) {
        $file = $upstream . $directory . strtr(substr($class, strlen($prefix)), '\\', '/') . '.php';
        if (str_starts_with($class, $prefix) && is_file($file)) {
            require $file;

            return;
        }
    }
});
